using PKHeX.Core;
using System;
using System.Collections.Generic;
using System.IO;
using System.Text.Json;


var baseDir = AppContext.BaseDirectory;
var pkmFileDirs = Directory.EnumerateDirectories(Path.Join("test-files", "pkm-files"));

var pkmClassByDir = new Dictionary<string, Func<byte[], PKM>>
{
    { "pk1", bytes => PokeList1.ReadFromSingle(bytes) },
    { "pk3", bytes => new PK3(bytes) },
    { "pk6", bytes => new PK6(bytes) },
    { "pk7", bytes => new PK7(bytes) },
    { "pk8", bytes => new PK8(bytes) },
    { "pk9", bytes => new PK9(bytes) },
    { "pa9", bytes => new PA9(bytes) },
    { "ph4", bytes => new PKH(bytes) },
};

static object PkmToJsonObject(PKM pk)
{
    if (pk is PK1 pk1)
    {
        return Pk1Object.Build(pk1);
    }
    else if (pk is PK3 pk3)
    {
        return Pk3Object.Build(pk3);
    }
    else if (pk is PK6 pk6)
    {
        return Pk6Object.Build(pk6);
    }
    else if (pk is PK7 pk7)
    {
        return Pk7Object.Build(pk7);
    }
    else if (pk is PK8 pk8)
    {
        return Pk8Object.Build(pk8);
    }
    else if (pk is PK9 pk9)
    {
        return Pk9Object.Build(pk9);
    }
    else if (pk is PA9 pa9)
    {
        return Pa9Object.Build(pa9);
    }
    else if (pk is PKH pkh)
    {
        return PkhObject.Build(pkh);
    }
    else
    {
        return new { };
    }
}

static byte[] PkmToEncryptedBytes(PKM pk)
{
    if (pk is PK6 pk6)
    {
        var data = new byte[pk.SIZE_STORED];
        pk6.WriteEncryptedDataStored(data);
        return data;

    }
    else if (pk is PK9 pk9)
    {
        var data = new byte[pk.SIZE_PARTY];
        pk9.WriteEncryptedDataParty(data);
        return data;

    }
    else if (pk is PA9 pa9)
    {
        var data = new byte[pk.SIZE_PARTY];
        pa9.WriteEncryptedDataParty(data);
        return data;
    }
    else
    {
        return null;
    }
}

foreach (var dir in pkmFileDirs)
{
    Console.WriteLine($"Found directory: {dir}");
    if (!pkmClassByDir.ContainsKey(Path.GetFileName(dir)))
    {
        Console.WriteLine($"No PKM class defined for directory: {dir}");
        continue;
    }
    var factory = pkmClassByDir[Path.GetFileName(dir)];

    foreach (var path in Directory.EnumerateFiles(dir, "*.p*", SearchOption.AllDirectories))
    {
        Console.WriteLine($"Processing: {path}");
        var bytes = File.ReadAllBytes(path);
        Console.WriteLine($"Size: {bytes.Length}");
        var pk = factory(bytes);

        var dto = PkmToJsonObject(pk);
        var json = JsonSerializer.Serialize(dto, new JsonSerializerOptions { WriteIndented = true });

        var jsonDir = Path.Combine("json", Path.GetFileName(dir));
        Directory.CreateDirectory(jsonDir);
        var outPath = Path.Combine(jsonDir, Path.GetFileNameWithoutExtension(path) + ".json");
        File.WriteAllText(outPath, json);
        Console.WriteLine($"Written: {outPath}");

        var encryptedBytes = PkmToEncryptedBytes(pk);
        if (encryptedBytes != null && encryptedBytes.Length > 0)
        {
            var encryptionDir = Path.Combine("encryption", Path.GetFileName(dir));
            Directory.CreateDirectory(encryptionDir);

            outPath = Path.Combine(encryptionDir, Path.GetFileNameWithoutExtension(path) + ".bin");
            File.WriteAllBytes(outPath, encryptedBytes);
        }
    }
}
