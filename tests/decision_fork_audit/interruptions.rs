use super::*;
use Instruction::*;

pub(super) fn exercise(audit: &mut Audit) {
    {
        // Returning from night to day during resolution requires a new
        // attachment, independent of the Aura's original target.
        const CYCLE: CardRules = spell(&[
            BecomeDayNight(DayNight::Night),
            BecomeDayNight(DayNight::Day),
        ]);
        let name = "Curse of Leeches";
        let mut t = Deal::new(&[name, "Opt"]).rules("Opt", &CYCLE).start(audit);
        let curse = t.id(name);
        t.cast(name, Some(Target::Player(P1)));
        t.pass();
        assert_eq!(t.game().object_view(curse).attached_to_player, Some(P1));
        t.resolve("Opt");
        assert_eq!(t.kind(), K::AsTransform);
        t.act(Action::ChooseAuraPlayerAttachment { player: P0 });
        assert_eq!(t.game().object_view(curse).attached_to_player, Some(P0));
    }
    {
        const MILL: CardRules = spell(&[Mill(PlayerSet::Controller, MillAmount::Fixed(2))]);
        let name = "Ludevic, Necrogenius";
        let mut t = Deal::new(&["Opt", name])
            .top(&["Grizzly Bears", "Bear Cub", "Forest"])
            .rules("Opt", &MILL)
            .start(audit);
        t.resolve("Opt");
        t.resolve(name);
        t.pass();
        t.announce_ability(name, 0);
        t.act(Action::ChooseX { value: 2 });
        t.finish_payment();
        t.pass();
        t.first(K::AsTransform);
    }
    const GAIN: CardRules = spell(&[GainLife(PlayerSet::Controller, 1)]);
    const LOSS: CardRules = spell(&[LoseLife(PlayerSet::Controller, 21)]);
    for (angel, other, spell, decision) in [
        (
            "Enduring Angel",
            "Enduring Angel",
            &LOSS,
            K::LifeLossReplacement,
        ),
        (
            "Angel of Vitality",
            "The Wind Crystal",
            &GAIN,
            K::LifeGainReplacement,
        ),
    ] {
        let mut t = Deal::new(&[angel, other, "Opt"])
            .rules("Opt", spell)
            .start(audit);
        t.resolve(other);
        t.resolve(angel);
        t.resolve("Opt");
        t.first(decision);
    }
    {
        let mut t = Deal::new(&["Undercity Sewers"])
            .top(&["Progenitus"])
            .other(&["Leyline of the Void"])
            .start(audit);
        t.land("Undercity Sewers");
        t.pass();
        t.pick(|a| {
            matches!(
                a,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Graveyard,
                    ..
                }
            )
        });
        t.first(K::ZoneReplacement);
    }
}
