using System.Linq;
using PKHeX.Core;

public static class Pk1Object
{

    public static object Build(PK1 pk)
    {
        pk.ResetPartyStats();
        var languageCode = Language.GetLanguageCode((LanguageID)pk.Language);
        var strings = GameInfo.GetStrings(languageCode);
        return new
        {
            pokemon_index = pk.SpeciesInternal,
            held_item_index = pk.HeldItem == 0 ? null : (object)pk.HeldItem,
            trainer_id = pk.TID16,
            exp = pk.EXP,
            evs = Util.EVs(pk),
            nickname = pk.Nickname,
            nickname_trash = System.Convert.ToHexString(pk.NicknameTrash),
            moves = Util.AllMoveData(pk, strings),
            dvs = Util.IVs(pk),
            trainer_name = pk.OriginalTrainerName,
            trainer_name_trash = System.Convert.ToHexString(pk.OriginalTrainerTrash),
            language = Util.FormatLanguageName(pk.Language),
            status_condition = pk.Status_Condition,
            type1 = pk.Type1,
            type2 = pk.Type2,
            level_stored = pk.Stat_Level,
            current_hp = pk.Stat_HPCurrent,
            stats = Util.Stats(pk),
        };
    }
}
