//! Reconstruct the private library and public opponent decisions of the same spell.
use super::*;

const CHALLENGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
        &[
            Instruction::SelectLibraryToExileRemember(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(2),
                    filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::Shuffle,
                },
                look: LibraryLook::Fixed(10),
                destination: LibraryPickDestination::Exile,
                public: false,
                maximum_mana_value: None,
            }),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::DeployRememberedExileUnderChooser,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(0),
            },
            Instruction::PutRememberedExiledPermanentsOntoBattlefield,
        ],
    ),
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    let mut trial = Deal::new(&["Cultivate"])
        .rules("Cultivate", &CHALLENGE)
        .top(&["Hill Giant", "Grizzly Bears", "Opt"])
        .start(audit);
    trial.cast("Cultivate", Some(Target::Player(P1)));
    trial.pass();
    assert_eq!(trial.kind(), K::EffectLibrarySelection);
    assert!(trial.game().observe(P1).library_selection.is_none());
    let look = trial.game().observe(P0).library_selection.unwrap();
    let looked = |name| {
        look.remaining
            .iter()
            .find(|object| object.card == named(name))
            .unwrap()
            .id
    };
    let first = looked("Hill Giant");
    let second = looked("Grizzly Bears");
    trial.act(Action::SelectLibrary { card: first });
    trial.act(Action::SelectLibrary { card: second });
    trial.act(Action::FinishLibrarySelection);
    assert_eq!(trial.kind(), K::EffectChoice);
    assert_eq!(trial.game().actor(), Some(P1));
    assert!(trial.game().observe(P0).library_selection.is_none());
    let object = trial.game().object_ref(second);
    trial.act(Action::ChooseEffectObject { object });
    for (id, player) in [(first, P0), (second, P1)] {
        let object = trial.game().object_view(id);
        assert_eq!(
            (object.zone, object.controller, object.owner),
            (Zone::Battlefield, player, P0)
        );
    }
}
