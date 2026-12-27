// LUMI • composition of self-rendered Windows layers. Requires .NET Framework 4.8.
// No audio, desktop capture, input injection or IPC with third-party windows.
// Build instructions: docs/film.md. Coordinates are in the 1920 x 1080 master.
using System;
using System.IO;
using System.Linq;
using System.Diagnostics;
using System.Globalization;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Runtime.InteropServices;
using System.Collections.Generic;
using G = System.Drawing.Graphics;
using P = System.Drawing.PointF;
using R = System.Drawing.RectangleF;
using GP = System.Drawing.Drawing2D.GraphicsPath;

internal sealed class Film : IDisposable {
    const int W = 1920, H = 1080, FPS = 30;
    const int Ink = 0x242351, Teal = 0x147575, Mist = 0xf8f7ff;
    static readonly string Dir = Path.Combine(".qa","film");
    static string PathIn(string file) {return Path.Combine(Dir, file);}
    static float Clamp(float x) {return Math.Min(1, Math.Max(0,x));}
    static float S(float x){x=Clamp(x);return x*x*(3-2*x);}
    static float Mix(float a,float b,float k) {return a+(b-a)*k;}
    static float Sin(double t) {return (float)Math.Sin(t);}
    static float Cos(double t) {return (float)Math.Cos(t);}
    static float Ease(float t,float a,float b) {return S((t-a)/(b-a));}
    static Color C(int x, float a=1f) {return Color.FromArgb((int)Math.Round(255*Clamp(a)),(x>>16)&255,(x>>8)&255,x&255);}
    static SolidBrush B(int c,float alpha=1) {return new SolidBrush(C(c,alpha));}
    static void Box(G g, int c,float a,float x,float y,float w,float h) {
        using(var b=B(c,a))g.FillRectangle(b,x,y,w,h);
    }
    static void Oval(G g,int c,float a,float x,float y,float w,float h) {
        using(var b=B(c,a))g.FillEllipse(b,x-w/2,y-h/2,w,h);
    }
    static GP Round(float x,float y,float w,float h,float r) {
        GP p=new GP();float d=Math.Min(r*2,Math.Min(w,h));
        p.AddArc(x,y,d,d,180,90);p.AddArc(x+w-d,y,d,d,270,90);
        p.AddArc(x+w-d,y+h-d,d,d,0,90);p.AddArc(x,y+h-d,d,d,90,90);p.CloseFigure();return p;
    }
    static void Pill(G g,int c,float a,float x,float y,float w,float h,float r) {
        using(var path=Round(x,y,w,h,r))using(var b=B(c,a))g.FillPath(b,path);
    }
    static void Stroke(G g,int c,float a,float width,float x,float y,float x2,float y2) {
        using(var p=new Pen(C(c,a),width)){p.StartCap=p.EndCap=LineCap.Round;g.DrawLine(p,x,y,x2,y2);}
    }
    static void Text(G g,string s,float x,float y,float size,int color,float a=1,bool bold=false,string face="Microsoft YaHei UI",float align=0) {
        if(a<=0 || s.Length==0)return;
        using(var f=new FontFamily(face))
        using(var path=new GP())
        using(var brush=B(color,a)) {
            path.AddString(s,f,(int)(bold?FontStyle.Bold:FontStyle.Regular),size,new P(0,0),StringFormat.GenericTypographic);
            var box=path.GetBounds();
            var state=g.Save();
            g.TranslateTransform(x-box.X-box.Width*align,y-box.Y);
            g.FillPath(brush,path);
            g.Restore(state);
        }
    }
    static G GraphicsFor(Bitmap bm) {
        G g=G.FromImage(bm);
        g.SmoothingMode=SmoothingMode.AntiAlias;
        g.PixelOffsetMode=PixelOffsetMode.HighQuality;
        g.InterpolationMode=InterpolationMode.HighQualityBicubic;
        g.CompositingQuality=CompositingQuality.HighSpeed;
        g.TextRenderingHint=TextRenderingHint.AntiAliasGridFit;
        return g;
    }
    static void ImageAt(G g,Image im,float x,float y,float w,float h,float a=1) {
        if (a<=0) return;
        using(var ia=new ImageAttributes()) {
            if(a<1) {var m=new ColorMatrix();m.Matrix33=Clamp(a);ia.SetColorMatrix(m);}
            ia.SetWrapMode(WrapMode.TileFlipXY);
            g.DrawImage(im,new Rectangle((int)Math.Round(x),(int)Math.Round(y),(int)Math.Round(w),(int)Math.Round(h)),0,0,im.Width,im.Height,GraphicsUnit.Pixel,ia);
        }
    }
    static void Spark(G g, float x,float y,float r,int c,float a,float narrow=0.7f){
        float w=r*narrow,k=.18f;
        using(var b=B(c,a))using(var p=new GP()){
            p.AddBezier(x,y-r,x+k*w,y-k*r,x+k*w,y-k*r,x+w,y);
            p.AddBezier(x+w,y,x+k*w,y+k*r,x+k*w,y+k*r,x,y+r);
            p.AddBezier(x,y+r,x-k*w,y+k*r,x-k*w,y+k*r,x-w,y);
            p.AddBezier(x-w,y,x-k*w,y-k*r,x-k*w,y-k*r,x,y-r);
            g.FillPath(b,p);
        }
    }

    static void Haze(G g,float x,float y,float w,float h,int color,float alpha) {
        using (GP p=new GP()) {
            p.AddEllipse(x-w,y-h,w*2,h*2);
            using(var glow=new PathGradientBrush(p)) {
                glow.CenterPoint=new P(x,y);glow.CenterColor=C(color,alpha);
                glow.SurroundColors=new Color[]{C(color,0)};
                glow.Blend=new Blend(){Positions=new float[]{0,.25f,.5f,.8f,1},Factors=new float[]{0,.09f,.40f,.88f,1}};
                g.FillPath(glow,p);
            }
        }
    }
    static void Shadow(G g,float x,float y,float w,float h,float r,float strength=1) {
        for(int n=1;n<=11;n++) {
            float spread=n*2.2f;
            Pill(g,0x20214c,strength*(1-n/14f)*.042f,x-spread,y-spread+6+n*.85f,w+spread*2,h+2*spread,r+spread);
        }
    }
    static void Gradient(G g, int[] colors,float[] pos) {
        using(var b=new LinearGradientBrush(new R(0,0,W,H),Color.Black,Color.White,90f)) {
            b.InterpolationColors=new ColorBlend(){Colors=colors.Select(x=>C(x)).ToArray(),Positions=pos};
            g.FillRectangle(b,0,0,W,H);
        }
    }
    static void Pine(G g,float x,float y,float h,int color,float a) {
        using(var p=new GP())using(var b=B(color,a)) {
            float w=h*.158f;
            p.StartFigure();
            p.AddLine(x,y-h,x+w*.07f,y-h*.89f);
            for(int k=0;k<5;k++){
                float u=1-k*.167f,d=w*(.34f+k*.169f);
                p.AddBezier(x+d*.18f,y-(u-.11f)*h,x+d*.60f,y-(u-.27f)*h,x+d*.82f,y-(u-.24f)*h,x+d,y-(u-.278f)*h);
                p.AddLine(x+d,y-(u-.278f)*h,x+d*.3f,y-(u-.247f)*h);
            }
            p.AddLine(x+w*.09f,y-.095f*h,x+w*.07f,y);
            p.AddLine(x+w*.07f,y,x-w*.07f,y);p.AddLine(x-w*.07f,y,x-w*.09f,y-.095f*h);
            for(int k=4;k>=0;k--){
                float u=1-k*.167f,d=w*(.34f+k*.169f);
                p.AddLine(x-d*.3f,y-(u-.247f)*h,x-d,y-(u-.278f)*h);
                p.AddBezier(x-d,y-(u-.278f)*h,x-d*.55f,y-(u-.25f)*h,x-d*.31f,y-(u-.145f)*h,x-d*.18f,y-(u-.1f)*h);
            }
            p.CloseFigure();
            g.FillPath(b,p);
        }
    }
    static float Hillside(float x,int layer){
        float amp=layer==0?60:layer==1?42:30;
        return 727+layer*57+amp*Sin(x/236f+.92f+layer*.9)+amp*.51f*Sin(x/109f+1+layer)+
            amp*.075f*Sin(x/29f+layer)-.00016f*(x-1050)*(x-1050);
    }
    static void Ridge(G g,int n,int c,bool trees) {
        var points=new List<P>();
        for(int x=-15;x<=W+15;x+=5){points.Add(new P(x,Hillside(x,n)));}
        using(var b=B(c)){using(var p=new GP()){
            p.AddCurve(points.ToArray());p.AddLine(W+15,910,-15,910);p.CloseFigure();g.FillPath(b,p);
        }}
        if(trees){
            var rnd=new Random(170+n);
            for(float x=0;x<W;x+=2+(float)rnd.NextDouble()*6){
                float h=9+(float)rnd.NextDouble()*25f*(.55f+Math.Abs(x-998)/840f);
                Pine(g,x,Hillside(x,n)+6,h,c,.93f);
            }
        }
    }
    static void Sand(G g,int c,float a,float extent,int amount,int seed) {
        Random rnd=new Random(seed);
        for(int k=0;k<amount;k++){
            float y=863+(float)rnd.NextDouble()*211;
            float x=Mix(-1,1,(float)rnd.NextDouble());
            x=x*Math.Abs(x)*extent+1390;
            float w=(float)rnd.NextDouble()*(y-700)*.21f;
            Stroke(g,c,a*(float)rnd.NextDouble(),1.6f,x-w*.5f,y,x+w*.5f,y);
        }
    }
    static Bitmap EnvironmentArt(bool night,bool desk) {
        Bitmap map = new Bitmap(W,H,PixelFormat.Format32bppPArgb);
        using(G g=GraphicsFor(map)){
            int[] colors=night?
                new int[]{0x111539,0x343976,0x7878b6,0xeaabb9,0xffce9d,0x786dac}:
                new int[]{0xb3d5f1,0xd1e6f8,0xf6eef9,0xffe4d6,0xfbd8bf,0xd7cbe8};
            Gradient(g,colors,new float[]{0,.26f,.5f,.735f,.84f,1});
            Haze(g,1400,553,776,594,night?0xe994a0:0xffbfb8,night?.35f:.53f);
            if(night){
                Haze(g,551,135,778,525,0x121742,.7f);
                Haze(g,1472,180,655,389,0x8489ff,.41f);
                Haze(g,938,330,340,330,0x776ee5,.21f);
            }else {
                Haze(g,390,207,870,698,0xffffff,.62f);
                Haze(g,1808,356,627,530,0xffcae3,.52f);
            }
            Random rnd=new Random(479);
            for(int i=0;i<4600;i++){
                float x=(float)rnd.NextDouble()*W;
                float y=655-.40f*x+Sin(x/273)*65+((float)rnd.NextDouble()+(float)rnd.NextDouble()-1)*392;
                float r=(float)rnd.NextDouble()*2.7f+.5f;
                if(y>0)Oval(g,0xfff7e6,(float)rnd.NextDouble()*(night?.57f:.50f),x,y,r,r);
            }
            int moon=night?0xffefce:0xfffbde;
            float mx=desk?1558:1480,my=desk?317:417;
            float rad=desk?118:251;
            Haze(g,mx,my,rad*2.35f,rad*2.35f,moon,.43f);
            Oval(g,moon,night?.9f:.85f,mx,my,rad*2,rad*2);
            using(var p=new Pen(C(0xfff9ed,night?.41f:.77f),1.65f)){
                g.DrawArc(p,mx-rad-19,my-rad-19,rad*2+38,rad*2+38,209,150);
                g.DrawArc(p,mx-rad-32,my-rad-32,rad*2+64,rad*2+64,175,92);
            }
            // Bands of light cross the disc and fade into the mist.
            for(int j=0;j<13;j++){
                float x=mx-210+(float)rnd.NextDouble()*600;
                float y=my+rad*(.1f+(float)rnd.NextDouble()*.93f);
                Haze(g,x,y,100+(float)rnd.NextDouble()*330,4+(float)rnd.NextDouble()*13,0xfff9ef,.44f);
            }
            Ridge(g,0,night?0x8f79ad:0xd6c4db,false);
            Ridge(g,1,night?0x67629c:0xb3b8d5,true);
            Ridge(g,2,night?0x454780:0x94a8c7,true);
            using(var lake=new LinearGradientBrush(new R(0,864,W,216),C(night?0x967eb1:0xd0d8e9),C(night?0x424879:0x9eb0d3),90)){
                g.FillRectangle(lake,0,864,W,216);
            }
            Haze(g,1395,878,638,108,0xffd1b0,.78f);
            Sand(g,0xffe4bc,.87f,430,350,133);
            Sand(g,night?0xf7e9ff:0xfff3ec,.39f,1600,295,9);
            Sand(g,night?0x4e4e87:0x7396bc,.48f,2200,360,25);
            if(night){
                for(int k=0;k<96;k++){
                    float x=(float)rnd.NextDouble()*W;
                    float y=840+(float)rnd.NextDouble()*16;
                    Oval(g,0xffda94,.65f,x,y,2.7f,2.7f);
                    if(k%9==0)Haze(g,x,y,18,17,0xffb561,.47f);
                }
            }
            if(!desk){
                for(int j=0;j<2;j++){
                    int c=night?(j==0?0x353666:0x242651):(j==0?0x7f91bd:0x667a9f);
                    for(int k=0;k<150;k++) {
                        float x=(float)rnd.NextDouble()*W;
                        float d=Math.Abs(x-W*.5f)/W*2;
                        float fade=Clamp((d-.42f)*1.6f);
                        float edge=1060-185*fade*fade+35*j;
                        float h=50+(float)rnd.NextDouble()*(48+240*fade*fade);
                        Pine(g,x,edge+44,h,c,1);
                    }
                }
                using(var b=B(night?0x232653:0x636e9c))using(var p=new GP()){
                    p.AddBezier(-80,866,690,1123,880,889,1504,931);
                    p.AddBezier(1504,931,1706,936,1848,985,1996,893);
                    p.AddLine(1996,1130,-80,1130);p.CloseFigure();g.FillPath(b,p);
                }
            }
            if(!night) {
                Haze(g,371,301,843,540,0xfffbfe,.55f);
            }
        }
        return map;
    }

    static void Dust(G g,float t,bool night,bool hero) {
        int color=night?0xffefb9:0xfffcf2;
        for(int k=0;k<(hero?103:54);k++) {
            float x=(k*331+79)%1940+14*Sin(t*.29+k*.48);
            float y=(k*197+67)%886+10*Cos(t*.36+k*4);
            float a=.22f+.78f*(1+Sin(t*(.82f+k*.006f)+k*11))/2;
            float d=k%6==0?8+4*a:1.8f+(k%4)*.61f;
            if(k%6==0) {
                Spark(g,x,y,d,color,a);
                Oval(g,color,a*.12f,x,y,d*2,d*2);
            } else Oval(g,color,a*.91f,x,y,d,d);
        }
        if(!hero)return;
        // Two soft, occasional meteor trails. Keep the headline clear.
        for(int j=0;j<2;j++) {
            float v=(t+1.2f+5.9f*j)%13f/1.75f;
            if (v>1)continue;
            float x=(j==0?1290:1830)-v*470,y=-20+v*250;
            float a=Sin(Math.PI*v);
            using(var b=new LinearGradientBrush(new P(x,y),new P(x+210,y-90),C(0xfff9ea,.9f*a),C(0xfff9ea,0)))
            using(var p=new Pen(b,2.5f))g.DrawLine(p,x,y,x+210,y-90);
            Spark(g,x,y,10*a,0xfff9d9,a);
        }
    }

    static void Shelf(G g,float top) {
        // Neutral, illustrated taskbar. No pinned apps from the host.
        int ink=0x253450;
        Box(g,0xeef5ff,.95f,0,top,W,H-top+2);
        Box(g,0xfffeff,.93f,0,top,W,1.4f);
        float y=top+(H-top)*.5f;
        var state=g.Save();g.TranslateTransform(950,y);
        // Small original system and project glyphs, drawn inside the strip.
        for(int k=0;k<4;k++)Pill(g,0x1383dd,1,-159+k%2*19,-18+k/2*19,17.5f,17.5f,1.4f);
        using(var p=new Pen(C(ink),3f))g.DrawEllipse(p,-83,-16,24,24);
        Stroke(g,ink,1,4,-62,5,-51,16);
        Pill(g,0x6478af,1,-9,-18,34,24,4);
        Pill(g,0xffffff,1,-4,-13,32,28,4);
        Pill(g,ink,1,-6,-11,32,28,4);
        Pill(g,0xffbd40,1,68,-15,19,24,3);
        Pill(g,0xe98a34,1,68,-10,41,26,4);
        Pill(g,0xffdb73,1,68,-6,41,22,4);
        Pill(g,0x857dca,1,149,-17,36,35,9);
        Spark(g,167,0,12,0xfff1c5,1);
        g.Restore(state);
        Stroke(g,ink,1,2,1688,y+4,1696,y-4);Stroke(g,ink,1,2,1696,y-4,1704,y+4);
        for(int k=0;k<4;k++)Pill(g,ink,1,1731+k*5,y+6-k*4,3,5+k*4,1);
        using(var p=new Pen(C(ink),1.9f))g.DrawRectangle(p,1772,y-6,22,14);
        Box(g,ink,1,1775,y-3,14,8);Box(g,ink,1,1796,y-2,2,6);
        Text(g,"09:41",1895,y-8,19,ink,1,false,"Segoe UI",1);
    }
    static void Cursor(G g,float x,float y,bool down,float zoom,float pulse) {
        var saved =g.Save();
        g.TranslateTransform(x,y);
        if(pulse>=0 && pulse<=1){
            float r=22+36*pulse;
            using(var p=new Pen(C(0xfffcf0,.85f*(1-pulse)),4))g.DrawEllipse(p,-r,-r,2*r,2*r);
            using(var p=new Pen(C(0x5558aa,.89f*(1-pulse)),3))g.DrawEllipse(p,-r+3,-r+3,2*r-6,2*r-6);
        }
        if(down)Oval(g,0xffca65,.49f,0,0,48,48);
        float scale=(down?.91f:1)*zoom;
        g.ScaleTransform(scale,scale);
        var pts=new P[]{new P(0,0),new P(2,36),new P(11,27),new P(18,43),new P(25,40),new P(18,24),new P(30,24)};
        using(var p=new Pen(C(0x141432,.25f),5))using(var b=B(0x151533,.23f)) {
            g.TranslateTransform(1,2);g.FillPolygon(b,pts);g.DrawPolygon(p,pts);g.TranslateTransform(-1,-2);
        }
        using(var p=new Pen(C(0x191830),2.6f))using(var b=B(0xffffff)){
            p.LineJoin=LineJoin.Round;g.FillPolygon(b,pts);g.DrawPolygon(p,pts);
        }
        g.Restore(saved);
    }
    static void Brand(G g,float x,float y,float scale,float a,bool dark) {
        var state=g.Save();
        g.TranslateTransform(x,y);g.ScaleTransform(scale,scale);
        int color = dark?0xfff7e3:Ink;
        float[] dx=new float[]{0,169,371,620};
        for(int i=0;i<4;i++) {
            string letter="LUMI".Substring(i,1);
            Text(g,letter,dx[i],0,215,color,a,false,"Georgia");
        }
        Spark(g,676,-42,32,0xffcd78,a,.82f);
        Spark(g,721,-67,10,0xfff6cb,a);
        g.Restore(state);
    }
    static void Header(G g,float t,string label,string title,string sub,float x,float y,bool dark,float a=1,float big=73) {
        int primary=dark?0xfff6de:Ink;
        int secondary=dark?0xf4eeff:0x464673;
        int accent=dark?0xffd38d:0x216f74;
        float u=Ease(t,0,.6f),v=Ease(t,.1f,.84f),k=Ease(t,.33f,1.04f);
        Spark(g,x+10,y+9+14*(1-u),14,accent,u*a,.82f);
        Text(g,label,x+36,y+14*(1-u),22,accent,a*u,true,"Segoe UI");
        Text(g,title,x,y+69+28*(1-v),big,primary,a*v,true);
        string[] lines=sub.Split('|');
        for(int j=0;j<lines.Length;j++)Text(g,lines[j],x+4,y+188+j*54+18*(1-k),36,secondary,a*k);
    }
    static void Fade(G g,int n) {
        foreach (int cut in new int[]{150,600,840,1050,1290,1530}) {
            int dx=Math.Abs(cut-n);
            if(dx>=11) continue;
            float v=S(1-dx/11f);
            Box(g,cut==1530?0x282353:0xfff7eb,v,0,0,W,H);
            break;
        }
        if(n<13)Box(g,0x141638,1-Ease(n,0,13),0,0,W,H);
        if(n>1781)Box(g,0x141638,Ease(n,1781,1799),0,0,W,H);
    }

    readonly Bitmap dawn, evening, nightDesk, clouds, paper, stats;
    readonly int[][] frames;
    readonly int[] monitor, notePlan;
    static int[] Parse(string text) {
        return text.Trim().Split(new[]{' ','\t'},StringSplitOptions.RemoveEmptyEntries).Select(int.Parse).ToArray();
    }
    Film() {
        string[] lines=File.ReadAllLines(PathIn("sequence.tsv"));
        monitor=Parse(lines[0]);
        frames=lines.Skip(1).Select(Parse).ToArray();
        if(frames.Length!=60*FPS || frames.Any(l=>l.Length!=16))throw new InvalidDataException("Incomplete film take");
        if(monitor[0]!=0||monitor[1]!=0|| monitor[2]!=1920||monitor[3]!=1008||monitor[5]!=144)
            throw new InvalidDataException("This camera layout expects 1920 x 1080 / 150% / bottom taskbar.");
        notePlan=Parse(File.ReadAllText(PathIn("note.txt")));
        paper=new Bitmap(PathIn("note.png"));
        stats=new Bitmap(Path.Combine("docs","media","evaluation-synthetic.png"));
        dawn=EnvironmentArt(false,false);
        evening=EnvironmentArt(true,false);
        nightDesk=EnvironmentArt(true,true);
        clouds=EnvironmentArt(false,true);
    }
    public void Dispose() {
        foreach(var bm in new[]{dawn,evening,nightDesk,clouds,paper,stats})bm.Dispose();
    }
    static Bitmap Art(string kind,int frame) {return new Bitmap(PathIn(kind+frame.ToString("0000")+".png"));}
    void Desktop(G g,int n,Bitmap pet) {
        int[] f=frames[n];
        bool memory=n>=1050, note=n>=600 && n<840;
        float time=n/30f,zoom=1,dx=0,dy=0;
        if(!note && !memory) {
            float follow=Ease(n,275,369)-Ease(n,477,526);
            zoom+=.89f*follow;
            dx=W*(1-zoom);
            dy=-(zoom-1)*(395+615*Ease(n,487,508));
        }
        if(memory) {
            zoom=1.82f+.12f*Ease(n,1050,1289);
            dx=1380-1432*zoom;dy=H*(1-zoom);
        }
        GStateStart(g,zoom,dx,dy);
        g.DrawImage(memory?nightDesk:clouds,new Rectangle(0,0,W,H));
        Dust(g,time,memory,false);
        Shelf(g,monitor[3]);
        if(f[13]>-5000) {
            int wx=f[13],wy=f[14];
            var state=g.Save();
            Shadow(g,wx,wy,notePlan[2],notePlan[3]-9,14,1.12f);
            using(var clip=Round(wx,wy,notePlan[2],notePlan[3]-9,13)){
                g.SetClip(clip,CombineMode.Intersect);
                g.DrawImage(paper,wx-notePlan[0],wy-notePlan[1],paper.Width,paper.Height);
            }
            g.Restore(state);
        }
        ImageAt(g,pet,f[1],f[2],f[3],f[4]);
        if(f[8]>-5000) {
            using(var q=Art("q",n)) {
                int qx=f[8],qy=f[9];
                Shadow(g,qx,qy,q.Width,q.Height,30,.82f);
                var state=g.Save();
                using(var clip=Round(qx,qy,q.Width,q.Height,29)) {
                    g.SetClip(clip,CombineMode.Intersect);
                    ImageAt(g,q,qx,qy,q.Width,q.Height);
                }
                g.Restore(state);
            }
        }
        if(f[10]>-5000) {
            using(var b=Art("b",n)) {
                ImageAt(g,b,f[10],f[11],b.Width,b.Height,f[12]/255f);
            }
        }
        g.ResetTransform();
        if(f[5]>-5000){
            int start=n;
            while(start>0 && start>n-16 && frames[start][7]==0)start--;
            while(start>0 && start>n-16 && frames[start][7]==1)start--;
            float halo=(start<=n-16 || (start==0 && f[7]==0))?-1:(n-start-1)/14f;
            Cursor(g,f[5]*zoom+dx,f[6]*zoom+dy,f[7]!=0,1.03f+(zoom-1)*.6f,halo);
        }
        if(n<600) {
            if(n<376) {
                Header(g,time-5,"01   /   DESKTOP","给它留个小角落","平时在任务栏散步。|拖到桌边，松手就能歇脚。",138,174,false,1-Ease(n,350,376));
            } else {
                Header(g,time-12.53f,"02   /   CHAT","轻点一下，聊两句","就地输入，按回车或点箭头发送。|点回工作窗口，输入框就收起。",138,174,false,1,69);
            }
        } else if (note) {
            Header(g,time-20,"03   /   WINDOWS","换个窗沿坐一会儿","挪动窗口，它也跟着走。",134,129,false,1,69);
        } else {
            // Keep the local-memory explanation legible over the magnified lake.
            using (var b=new LinearGradientBrush(new R(0,0,1120,H),C(0x282856,.86f),C(0x282856,0),0f)) {
                g.FillRectangle(b,0,0,1120,H);
            }
            Header(g,time-35,"05   /   MEMORY","我该怎么叫你？","说「记住」，让它写进本机记忆册。|可以逐条忘记，也可以全部清空。",125,235,true,1,75);
            float a=Ease(n,1153,1174);
            Stroke(g,0xffde9d,a*.78f,2,132,613,220,613);
            Text(g,"普通聊天只留在本次运行中",131,655,29,0xfff1de,a);
        }
    }
    static void GStateStart(G g,float zoom,float x,float y) {
        g.TranslateTransform(x,y);g.ScaleTransform(zoom,zoom);
    }
    static void Who(G g,Bitmap pet,float x,float feet,float w) {
        float h=w*pet.Height/pet.Width;
        ImageAt(g,pet,x-w/2,feet-h*337/360,w,h);
    }
    static void BorderLeaves(G g,float t) {
        for(int j=0;j<2;j++){
            for (int i=0;i<13;i++) {
                var s=g.Save();
                g.TranslateTransform(j==0?i*23:1920-i*20,1077+19*Cos(i*19.8));
                g.RotateTransform((j==0?1:-1)*(19*Sin(i*3.7)+11+3*Sin(t*1.41+i*.7)));
                float h=124+42*Cos(i*.54f)+11*Sin(i*3.15);
                using(var b=B(i%2==0?0x191c43:0x282755))using(var p=new GP()){
                    p.AddBezier(0,14,-44,-h*.4f,8,-h*.8f,0,-h);
                    p.AddBezier(0,-h,32,-h*.65f,35,-h*.25f,0,14);
                    g.FillPath(b,p);
                }
                Stroke(g,0x7967ac,.4f,1,0,-5,5,-h*.7f);
                g.Restore(s);
            }
        }
    }

    void Story(G g,int n,Bitmap pet) {
        float t=n/30f;
        bool book=n>=1290 && n<1530;
        g.DrawImageUnscaled(book?clouds:evening,0,0);
        Dust(g,t,!book,!book);
        if(n<150) {
            float a=Ease(t,.3f,1.33f);
            Brand(g,161,347+26*(1-a),1.015f,a,true);
            Text(g,"住在桌面边上的小狐狸",166,591+20*(1-a),55,0xfff6e5,Ease(t,.99f,1.97f),true);
            float m=Ease(t,1.37f,2.26f);
            Stroke(g,0xffdd98,m,2.6f,169,717,253,717);
            Text(g,"WINDOWS  11      /      1.2",285,706,24,0xfff1d3,m,true,"Segoe UI");
            Who(g,pet,1375,947,855+16*Ease(t,0,5));
        } else if(n<1050) {
            Header(g,t-28,"04   /   A LITTLE LIFE","没人叫，也有事忙","好奇了追光，困了打盹。|它偶尔会说起自己正在做的事。",137,209,true,1,74);
            float a=Ease(t,31.47f,32.22f);
            Text(g,"8 章星图   ·   12 封随陪伴时长送达的信",141,599,32,0xffdfa9,a,true);
            Who(g,pet,1386,946,796);
            if(frames[n][10]>-5000)using(var b=Art("b",n)) {
                float w=b.Width*1.88f;
                ImageAt(g,b,1385-w*.5f,167,w,b.Height*1.88f,frames[n][12]/255f);
            }
        } else if(book) {
            // The numbers are an actual model evaluation from a synthetic stream.
            float a=Ease(t,43,43.8f);
            Header(g,t-43,"06   /   OPTIONAL LEARNING","慢慢熟悉你的节奏","你授权后，它才从时段和白名单|应用切换顺序中，预测下一款应用。",117,150,false,1,66);
            float b=Ease(t,46.1f,47.07f);
            Stroke(g,0x616897,b*.8f,2,125,527,208,527);
            Text(g,"猜得准不准，看实际切换。",123,572,36,Ink,b);
            Text(g,"何时少打扰，听你的反馈。",123,630,36,Ink,b);
            Text(g,"默认关闭，随时暂停或清空",123,738,30,Ink,b,true);
            float ww=846+45*Ease(t,43,51),height=ww*stats.Height/stats.Width;
            float x=1360-ww*.5f,y=214+32*(1-a);
            Shadow(g,x,y,ww,height,22);
            var s=g.Save();
            using(var clip=Round(x,y,ww,height,22)){
                g.SetClip(clip);
                ImageAt(g,stats,x,y,ww,height);
            }
            g.Restore(s);
            Pill(g,0x354170,1,x+38,y-35,311,54,27);
            Text(g,"预测效果  /  合成数据示例",x+194,y-20,23,0xffffff,1,true,"Microsoft YaHei UI",.5f);
            Who(g,pet,956,954,360);
        } else {
            float a=1-Ease(n,1651,1678);
            if(a>0) {
                Header(g,t-51,"07   /   QUIET","你忙，我就安静些","安静模式不主动搭话。|打开全屏应用时，它会自动让开。",142,231,true,a,72);
            }
            float b=Ease(n,1667,1696);
            if(b>0) {
                Brand(g,159,335+30*(1-b),.96f,b,true);
                Text(g,"在你的桌面，慢慢长大。",164,560+16*(1-b),48,0xfff4db,b,true);
            }
            float k=Ease(n,1584,1613);
            Stroke(g,0xffe9af,k,2,149,719,211,719);
            Text(g,"默认离线    /    云端模型需单独授权",236,704,28,0xfff3df,k,true);
            Who(g,pet,1390,944,842-24*Ease(n,1530,1800));
        }
        if(!book)BorderLeaves(g,t);
    }
    void Frame(Bitmap frame,int n) {
        if(frames[n][0]!=n)throw new InvalidDataException("Missing frame");
        using(G g=GraphicsFor(frame))
        using(var pet=Art("p",n)) {
            if(n<150 || (n>=840&&n<1050)||n>=1290)Story(g,n,pet);
            else Desktop(g,n,pet);
            Fade(g,n);
        }
    }
    void Review(int[] numbers) {
        using (var frame=new Bitmap(W,H,PixelFormat.Format32bppPArgb)) {
            foreach(int i in numbers) {
                Frame(frame,i);
                frame.Save(PathIn("view"+i+".png"),ImageFormat.Png);
            }
        }
    }
    static string Quoted(string value) {return "\""+value.Replace("\"","")+"\"";}
    void Render(string ffmpeg, string output,int speed) {
        if(File.Exists(output)) throw new IOException("Choose a fresh output filename.");
        string args="-hide_banner -loglevel error -n -f rawvideo -pix_fmt bgra -video_size 1920x1080 -framerate "+(FPS/speed)
            +" -i pipe:0 -an "+(speed>1?"-vf scale=960:540:flags=lanczos ":"")
            +"-c:v libx264 -preset "+(speed>1?"veryfast":"fast")+" -threads 5 -crf "+(speed>1?19:16)
            +" -pix_fmt yuv420p -movflags +faststart "+Quoted(output);
        var info=new ProcessStartInfo(ffmpeg,args);
        info.UseShellExecute=false;
        info.RedirectStandardInput=true;
        info.CreateNoWindow=true;
        using(var process=Process.Start(info))
        using (var frame=new Bitmap(W,H,PixelFormat.Format32bppPArgb)) {
            byte[] buffer=new byte[W*H*4];
            Stopwatch sw=Stopwatch.StartNew();
            try {
                using(Stream input=process.StandardInput.BaseStream){
                    for(int n=0;n<frames.Length;n+=speed){
                        Frame(frame,n);
                        var view=frame.LockBits(new Rectangle(0,0,W,H),ImageLockMode.ReadOnly,PixelFormat.Format32bppPArgb);
                        try {
                            if(view.Stride!=4*W)throw new InvalidOperationException();
                            Marshal.Copy(view.Scan0,buffer,0,buffer.Length);
                        } finally {frame.UnlockBits(view);}
                        input.Write(buffer,0,buffer.Length);
                        if(n%150==0)Console.WriteLine("frame {0} / 1800, {1:N1} seconds",n,sw.Elapsed.TotalSeconds);
                    }
                }
            } finally {
                process.WaitForExit();
            }
            if(process.ExitCode!=0)throw new IOException("FFmpeg encoding failed.");
            Console.WriteLine("Rendered 60 s in {0:N1} s.",sw.Elapsed.TotalSeconds);
        }
    }
    static int Main(string[] args) {
        try {
            CultureInfo.DefaultThreadCurrentCulture=CultureInfo.InvariantCulture;
            using (var f=new Film()) {
                if(args[0]=="review") f.Review(args.Skip(1).Select(int.Parse).ToArray());
                else if(args[0]=="render" || args[0]=="draft")f.Render(args[1],args[2],args[0]=="draft"?3:1);
                else throw new ArgumentException("review, draft or render");
            }
            return 0;
        }catch(Exception e){Console.Error.WriteLine(e.Message);Console.Error.WriteLine(e.StackTrace);return 1;}
    }
}
