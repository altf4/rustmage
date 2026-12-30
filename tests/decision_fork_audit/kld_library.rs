//! Reconstruct private opponent-library selection and its random continuation.
use super::*;

#[test]
fn kld_private_library_cast_choice_reconstructs_its_look_and_remainder() {
    const CHOOSE: CardRules = CardRules {
        effect: Effect::Creature(2, 3),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            program: &[Instruction::SelectTargetLibraryFaceDownCast { look: 4 }],
        }],
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    {
        let mut trial = Deal::new(&["Grizzly Bears"])
            .rules("Grizzly Bears", &CHOOSE)
            .other_top(&["Island", "Shock", "Opt", "Mountain"])
            .start(&mut audit);
        trial.cast("Grizzly Bears", None);
        trial.pass();
        trial.act(Action::ChooseTarget {
            target: Target::Player(P1),
        });
        trial.pass();
        assert_eq!(trial.kind(), K::EffectLibrarySelection);
        let choice = trial.game().observe(P0).library_selection.unwrap();
        assert!(trial.game().observe(P1).library_selection.is_none());
        let source = choice
            .remaining
            .iter()
            .find(|card| card.card == named("Shock"))
            .unwrap();
        let chosen = source.id;
        let unchosen = choice
            .remaining
            .iter()
            .filter(|card| card.id != chosen)
            .map(|card| card.id)
            .collect::<Vec<_>>();
        trial.act(Action::SelectLibrary { card: chosen });
        trial.act(Action::FinishLibrarySelection);
        let exiled = trial.game().object_ref(chosen);
        assert!(trial.game().exiled_face_down(exiled));
        assert!(
            trial
                .game()
                .observe(P0)
                .objects
                .iter()
                .any(|card| card.reference == exiled)
        );
        assert!(
            !trial
                .game()
                .observe(P1)
                .objects
                .iter()
                .any(|card| card.reference == exiled)
        );
        assert!(
            unchosen
                .iter()
                .all(|&card| trial.game().object_view(card).zone == Zone::Library)
        );
        trial.act(Action::AnnounceExile { card: chosen });
        trial.act(Action::ChooseTarget {
            target: Target::Player(P1),
        });
        trial.pay();
        trial.pass();
        assert_eq!(trial.game().state.players[P1.index()].life, 18);
    }
    audit.check(&[K::EffectLibrarySelection]);
}

// The effective reveal quantity must survive normal artifact entry choices
// in every reconstructed world, before the spell deals its damage.
#[test]
fn kld_reveal_count_survives_owned_artifact_entry() {
    const EXPERIMENT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::SelectLibraryToRememberEntryCount {
                    effect: LibrarySelectionEffect {
                        spec: LibrarySelectionSpec {
                            count: LibrarySelectionCount::Fixed(1),
                            filter: LibrarySelectionFilter::Kinds(ARTIFACT_KIND),
                            optional: false,
                            reveal: true,
                            remainder: LibraryRemainder::BottomRandom,
                        },
                        look: LibraryLook::UntilMatch(LibrarySelectionFilter::Kinds(ARTIFACT_KIND)),
                        destination: LibraryPickDestination::Battlefield,
                        public: true,
                        maximum_mana_value: None,
                    },
                    kinds: ARTIFACT_KIND,
                },
                Instruction::DamagePlayers(PlayerSet::Controller, AmountValue::MovedCount),
            ],
        ),
        ..CardRules::EMPTY
    };
    const ARTIFACT: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            entry_choice: Some(EntryChoiceKind::Color),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    {
        let mut trial = Deal::new(&["Opt"])
            .rules("Opt", &EXPERIMENT)
            .rules("Mind Stone", &ARTIFACT)
            .top(&["Shock", "Forest", "Mind Stone"])
            .start(&mut audit);
        trial.cast("Opt", None);
        trial.pass();
        if trial.kind() == K::EffectLibrarySelection {
            trial.pick(|action| matches!(action, Action::SelectLibrary { .. }));
            trial.act(Action::FinishLibrarySelection);
        }
        assert_eq!(trial.kind(), K::EntryValue);
        let public: Vec<_> = trial
            .game()
            .observe(P1)
            .zone_reveals
            .iter()
            .map(|event| event.card)
            .collect();
        assert_eq!(trial.game().state.players[P0.index()].life, 20);
        trial.act(Action::ChooseEntryValue {
            value: EntryChoiceValue::Color(ChoiceColor::Blue),
        });
        assert_eq!(trial.game().state.players[P0.index()].life, 17);
        assert_eq!(
            public,
            [named("Shock"), named("Forest"), named("Mind Stone")]
        );
        assert_eq!(
            trial.game().object_view(trial.id("Mind Stone")).zone,
            Zone::Battlefield
        );
    }
    audit.check(&[K::EntryValue]);
}
