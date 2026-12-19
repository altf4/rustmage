use super::*;
use Instruction::*;

pub(super) fn exercise(audit: &mut Audit) {
    const BODY: CardRules = opener(3, 3);
    const fn target(program: &'static [Instruction]) -> CardRules {
        CardRules {
            effect: Effect::Spell(
                TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                    opponent_only: true,
                })),
                program,
            ),
            ..CardRules::EMPTY
        }
    }
    const HIDDEN: CardRules = target(&[PartitionLibraryPiles(3)]);
    const OTHER: CardRules = target(&[OpponentPartitionsHiddenLibraryPiles(3)]);
    const PUBLIC: CardRules = target(&[PartitionRevealedLibraryPiles(3)]);
    const OTHER_PUBLIC: CardRules = target(&[OpponentPartitionsRevealedLibraryPiles(
        AmountValue::Fixed(3),
    )]);
    const REVEAL_ONE: CardRules = target(&[ExileTopInTwoPiles(2)]);
    const PERMANENTS: CardRules = target(&[PartitionTargetPlayersPermanents]);
    const TYPES: CardRules = target(&[KeepOneOfEachPermanentType]);
    // Each assignment, reveal and final selection has its own evidence boundary.
    for (effect, actors) in [
        (&HIDDEN, &[P0, P0, P0, P1][..]),
        (&OTHER, &[P1, P1, P1, P0][..]),
        (&PUBLIC, &[P0, P0, P0, P1][..]),
        (&OTHER_PUBLIC, &[P1, P1, P1, P0][..]),
        (&REVEAL_ONE, &[P0, P1][..]),
        (&PERMANENTS, &[P0, P0, P1][..]),
        (&TYPES, &[P1][..]),
    ] {
        let mut t = Deal::new(&["Opt"])
            .other(&["Grizzly Bears", "Bear Cub"])
            .rules("Grizzly Bears", &BODY)
            .rules("Bear Cub", &BODY)
            .rules("Opt", effect)
            .top(&["Plains", "Island", "Shock", "Divination"])
            .start(audit);
        t.cast("Opt", Some(Target::Player(P1)));
        t.pass();
        for &actor in actors {
            assert_eq!(t.game().actor(), Some(actor));
            t.first(K::LinkedChoice);
        }
        assert_eq!(t.kind(), K::Priority);
    }
}
