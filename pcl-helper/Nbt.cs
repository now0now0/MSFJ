using System;
using System.Collections.Generic;
using System.IO;
using System.IO.Compression;
using System.Text;

namespace MsfjPcl
{
    internal abstract class NbtTag
    {
        public byte Type;
        public string Name = "";
        public abstract void Read(BinaryReader r);
        public abstract void Write(BinaryWriter w);
    }

    internal sealed class NbtByte : NbtTag
    {
        public byte Value;
        public NbtByte() { Type = 1; }
        public NbtByte(byte v) : this() { Value = v; }
        public override void Read(BinaryReader r) { Value = r.ReadByte(); }
        public override void Write(BinaryWriter w) { w.Write(Value); }
    }

    internal sealed class NbtShort : NbtTag
    {
        public short Value;
        public NbtShort() { Type = 2; }
        public override void Read(BinaryReader r) { Value = ReadShort(r); }
        public override void Write(BinaryWriter w) { WriteShort(w, Value); }
        internal static short ReadShort(BinaryReader r) { return (short)((r.ReadByte() << 8) | r.ReadByte()); }
        internal static void WriteShort(BinaryWriter w, short v) { w.Write((byte)(v >> 8)); w.Write((byte)v); }
    }

    internal sealed class NbtInt : NbtTag
    {
        public int Value;
        public NbtInt() { Type = 3; }
        public NbtInt(int v) : this() { Value = v; }
        public override void Read(BinaryReader r) { Value = (r.ReadByte() << 24) | (r.ReadByte() << 16) | (r.ReadByte() << 8) | r.ReadByte(); }
        public override void Write(BinaryWriter w) { w.Write((byte)(Value >> 24)); w.Write((byte)(Value >> 16)); w.Write((byte)(Value >> 8)); w.Write((byte)Value); }
        public int ReadValue(BinaryReader r) { Read(r); return Value; }
    }

    internal sealed class NbtLong : NbtTag
    {
        public long Value;
        public NbtLong() { Type = 4; }
        public override void Read(BinaryReader r) { long v = 0; for (int i = 0; i < 8; i++) v = (v << 8) | r.ReadByte(); Value = v; }
        public override void Write(BinaryWriter w) { for (int i = 7; i >= 0; i--) w.Write((byte)(Value >> (8 * i))); }
    }

    internal sealed class NbtFloat : NbtTag
    {
        public float Value;
        public NbtFloat() { Type = 5; }
        public override void Read(BinaryReader r) { byte[] b = r.ReadBytes(4); Array.Reverse(b); Value = BitConverter.ToSingle(b, 0); }
        public override void Write(BinaryWriter w) { byte[] b = BitConverter.GetBytes(Value); Array.Reverse(b); w.Write(b); }
    }

    internal sealed class NbtDouble : NbtTag
    {
        public double Value;
        public NbtDouble() { Type = 6; }
        public override void Read(BinaryReader r) { byte[] b = r.ReadBytes(8); Array.Reverse(b); Value = BitConverter.ToDouble(b, 0); }
        public override void Write(BinaryWriter w) { byte[] b = BitConverter.GetBytes(Value); Array.Reverse(b); w.Write(b); }
    }

    internal sealed class NbtString : NbtTag
    {
        public string Value = "";
        public NbtString() { Type = 8; }
        public NbtString(string v) : this() { Value = v; }
        public override void Read(BinaryReader r)
        {
            int len = NbtShort.ReadShort(r);
            Value = Encoding.UTF8.GetString(r.ReadBytes(len));
        }
        public override void Write(BinaryWriter w)
        {
            byte[] b = Encoding.UTF8.GetBytes(Value);
            NbtShort.WriteShort(w, (short)b.Length);
            w.Write(b);
        }
    }

    internal sealed class NbtList : NbtTag
    {
        public byte ElementType;
        public List<NbtTag> Items = new List<NbtTag>();
        public NbtList() { Type = 9; }
        public override void Read(BinaryReader r)
        {
            ElementType = r.ReadByte();
            int len = new NbtInt().ReadValue(r);
            for (int i = 0; i < len; i++)
            {
                NbtTag item = NbtFactory.Create(ElementType);
                item.Read(r);
                Items.Add(item);
            }
        }
        public override void Write(BinaryWriter w)
        {
            w.Write(ElementType);
            new NbtInt(Items.Count).Write(w);
            foreach (NbtTag item in Items) item.Write(w);
        }
    }

    internal sealed class NbtCompound : NbtTag
    {
        public List<NbtTag> Children = new List<NbtTag>();
        public NbtCompound() { Type = 10; }
        public NbtTag Find(string name) { return Children.Find(c => c.Name == name); }
        public override void Read(BinaryReader r)
        {
            while (true)
            {
                byte type = r.ReadByte();
                if (type == 0) return;
                NbtTag tag = NbtFactory.Create(type);
                tag.Name = ReadName(r);
                tag.Read(r);
                Children.Add(tag);
            }
        }
        public override void Write(BinaryWriter w)
        {
            foreach (NbtTag tag in Children)
            {
                w.Write(tag.Type);
                WriteName(w, tag.Name);
                tag.Write(w);
            }
            w.Write((byte)0);
        }
        public static string ReadName(BinaryReader r)
        {
            int len = NbtShort.ReadShort(r);
            return Encoding.UTF8.GetString(r.ReadBytes(len));
        }
        public static void WriteName(BinaryWriter w, string name)
        {
            byte[] b = Encoding.UTF8.GetBytes(name ?? "");
            NbtShort.WriteShort(w, (short)b.Length);
            w.Write(b);
        }
    }

    internal sealed class NbtByteArray : NbtTag
    {
        public byte[] Value = new byte[0];
        public NbtByteArray() { Type = 7; }
        public override void Read(BinaryReader r) { int len = new NbtInt().ReadValue(r); Value = r.ReadBytes(len); }
        public override void Write(BinaryWriter w) { new NbtInt(Value.Length).Write(w); w.Write(Value); }
    }

    internal sealed class NbtIntArray : NbtTag
    {
        public int[] Value = new int[0];
        public NbtIntArray() { Type = 11; }
        public override void Read(BinaryReader r) { int len = new NbtInt().ReadValue(r); Value = new int[len]; for (int i = 0; i < len; i++) Value[i] = new NbtInt().ReadValue(r); }
        public override void Write(BinaryWriter w) { new NbtInt(Value.Length).Write(w); foreach (int v in Value) new NbtInt(v).Write(w); }
    }

    internal sealed class NbtLongArray : NbtTag
    {
        public long[] Value = new long[0];
        public NbtLongArray() { Type = 12; }
        public override void Read(BinaryReader r) { int len = new NbtInt().ReadValue(r); Value = new long[len]; for (int i = 0; i < len; i++) { NbtLong t = new NbtLong(); t.Read(r); Value[i] = t.Value; } }
        public override void Write(BinaryWriter w) { new NbtInt(Value.Length).Write(w); foreach (long v in Value) { NbtLong t = new NbtLong(); t.Value = v; t.Write(w); } }
    }

    internal static class NbtFactory
    {
        public static NbtTag Create(byte type)
        {
            switch (type)
            {
                case 1: return new NbtByte();
                case 2: return new NbtShort();
                case 3: return new NbtInt();
                case 4: return new NbtLong();
                case 5: return new NbtFloat();
                case 6: return new NbtDouble();
                case 7: return new NbtByteArray();
                case 8: return new NbtString();
                case 9: return new NbtList();
                case 10: return new NbtCompound();
                case 11: return new NbtIntArray();
                case 12: return new NbtLongArray();
                default: throw new InvalidDataException("Unsupported NBT tag " + type);
            }
        }
    }

    internal static class ServerList
    {
        public static void Add(string pclDir, string serverName, string address)
        {
            string mcDir = FindMcDir(pclDir);
            Directory.CreateDirectory(mcDir);
            string path = Path.Combine(mcDir, "servers.dat");
            NbtCompound root;
            if (File.Exists(path))
            {
                using (FileStream fs = File.OpenRead(path))
                using (GZipStream gz = new GZipStream(fs, CompressionMode.Decompress))
                using (BinaryReader r = new BinaryReader(gz, Encoding.UTF8))
                {
                    byte type = r.ReadByte();
                    NbtCompound.ReadName(r);
                    root = new NbtCompound();
                    root.Read(r);
                }
            }
            else
            {
                root = new NbtCompound();
            }

            NbtList list = root.Find("servers") as NbtList;
            if (list == null)
            {
                list = new NbtList { ElementType = 10, Name = "servers" };
                root.Children.Add(list);
            }

            NbtCompound existing = null;
            foreach (NbtTag tag in list.Items)
            {
                NbtCompound c = tag as NbtCompound;
                if (c == null) continue;
                NbtString ip = c.Find("ip") as NbtString;
                if (ip != null && string.Equals(ip.Value, address, StringComparison.OrdinalIgnoreCase)) { existing = c; break; }
            }
            if (existing == null)
            {
                NbtCompound c = new NbtCompound();
                c.Children.Add(new NbtString(serverName) { Name = "name" });
                c.Children.Add(new NbtString(address) { Name = "ip" });
                c.Children.Add(new NbtByte(0) { Name = "acceptTextures" });
                list.Items.Add(c);
            }
            else
            {
                NbtString name = existing.Find("name") as NbtString;
                if (name != null) name.Value = serverName;
            }

            // Write to a sibling temp file first. File.Replace keeps the
            // existing servers.dat intact if anything fails, and leaves no
            // .bak-* files behind on successful installs.
            string temp = path + ".msfj-tmp-" + Guid.NewGuid().ToString("N");
            try
            {
                using (FileStream fs = File.Create(temp))
                using (GZipStream gz = new GZipStream(fs, CompressionMode.Compress))
                using (BinaryWriter w = new BinaryWriter(gz, Encoding.UTF8))
                {
                    w.Write((byte)10);
                    NbtCompound.WriteName(w, "");
                    root.Write(w);
                }
                if (File.Exists(path))
                {
                    try
                    {
                        File.Replace(temp, path, null, true);
                    }
                    catch
                    {
                        File.Copy(temp, path, true);
                    }
                }
                else
                {
                    File.Move(temp, path);
                }
            }
            finally
            {
                try { if (File.Exists(temp)) File.Delete(temp); } catch { }
            }
        }

        private static string FindMcDir(string pclDir)
        {
            string local = Path.Combine(pclDir, ".minecraft");
            if (Directory.Exists(local)) return local;
            string parent = Path.Combine(Path.GetDirectoryName(pclDir), ".minecraft");
            if (Directory.Exists(parent)) return parent;
            return local;
        }
    }
}
