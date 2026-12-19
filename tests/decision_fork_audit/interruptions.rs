use super::*;
use Instruction::*;

pub(super) fn exercise(audit: &mut Audit) {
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
