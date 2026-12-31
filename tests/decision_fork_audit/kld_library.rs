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
                Instruction::RevealUntilMatchToBattlefieldRememberCount(
                    LibrarySelectionFilter::Kinds(ARTIFACT_KIND),
                ),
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

#[test]
fn public_opposing_library_offer_reconstructs_before_each_of_two_free_casts() {
    const REVEAL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            &[Instruction::RevealTargetLibraryCastFreeElseGraveyard {
                cards: 3,
                casts: 2,
                spell_kinds: INSTANT_OR_SORCERY,
            }],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    {
        let mut trial = Deal::new(&["Opt"])
            .rules("Opt", &REVEAL)
            .other_top(&["Shock", "Divination", "Island", "Consider"])
            .start(&mut audit);
        trial.cast("Opt", Some(Target::Player(P1)));
        trial.pass();

        assert_eq!(trial.kind(), K::ResolutionCasts);
        let look = trial.game().observe(P0).library_cast_look.unwrap();
        assert!(look.public);
        assert_eq!(look.player, P1);
        let ids: Vec<_> = look.cards.iter().map(|entry| entry.reference).collect();
        let other_look = trial.game().observe(P1).library_cast_look.unwrap();
        assert_eq!(
            other_look
                .cards
                .iter()
                .map(|entry| entry.reference)
                .collect::<Vec<_>>(),
            ids
        );
        assert_eq!(
            look.cards
                .iter()
                .map(|entry| entry.card)
                .collect::<Vec<_>>(),
            [named("Shock"), named("Divination"), named("Island")]
        );

        trial.act(Action::CastRevealedDuringResolution {
            object: ids[0],
            face: CastFace::Normal,
        });
        trial.act(Action::ChooseTarget {
            target: Target::Player(P1),
        });
        if trial.kind() == K::PayCosts {
            trial.pay();
        }

        assert_eq!(trial.kind(), K::ResolutionCasts);
        assert_eq!(trial.game().state.stack.len(), 1);
        assert_eq!(trial.game().state.players[P1.index()].life, STARTING_LIFE);
        trial.act(Action::CastRevealedDuringResolution {
            object: ids[1],
            face: CastFace::Normal,
        });
        if trial.kind() == K::PayCosts {
            trial.pay();
        }

        assert_eq!(trial.kind(), K::Priority);
        assert_eq!(trial.game().state.stack.len(), 2);
        assert_eq!(trial.game().object_view(ids[2].card).zone, Zone::Graveyard);
        assert!(trial.game().observe(P1).library_cast_look.is_none());
    }
    audit.check(&[K::ResolutionCasts]);
}

#[test]
fn publicly_revealed_library_remainder_keeps_exact_evidence_during_zone_replacements() {
    const REVEAL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            &[Instruction::RevealTargetLibraryCastFreeElseGraveyard {
                cards: 3,
                casts: 1,
                spell_kinds: INSTANT_OR_SORCERY,
            }],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    {
        let mut trial = Deal::new(&["Rest in Peace", "Opt"])
            .rules("Opt", &REVEAL)
            .other_top(&["Island", "Progenitus", "Progenitus", "Shock"])
            .start(&mut audit);
        trial.resolve("Rest in Peace");
        if !trial.game().state.stack.is_empty() {
            trial.pass();
        }
        trial.cast("Opt", Some(Target::Player(P1)));
        trial.pass();

        assert_eq!(trial.kind(), K::ZoneReplacement);
        let choice = trial.game().observe(P1).zone_replacement_choice.unwrap();
        assert_eq!(choice.card, Some(named("Progenitus")));
        assert_eq!(choice.from, Zone::Library);
        assert!(choice.choices.contains(&ZoneReplacementKind::Exile));
        assert!(choice.choices.contains(&ZoneReplacementKind::RevealShuffle));
        assert!(trial.game().observe(P0).zone_replacement_choice.is_none());

        let owner_view = trial.game().observe(P1).library_cast_look.unwrap();
        let subjects: Vec<_> = owner_view.cards.iter().map(|card| card.reference).collect();
        assert_eq!(
            owner_view
                .cards
                .iter()
                .map(|card| card.card)
                .collect::<Vec<_>>(),
            [named("Island"), named("Progenitus"), named("Progenitus")]
        );
        let viewer = trial.game().observe(P0);
        let public_look = viewer.library_cast_look.unwrap();
        assert!(public_look.public);
        assert_eq!(
            public_look
                .cards
                .iter()
                .map(|card| card.reference)
                .collect::<Vec<_>>(),
            subjects
        );
        assert_eq!(viewer.zone_reveals.len(), 3);

        trial.act(Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::Exile,
        });
        assert_eq!(trial.kind(), K::ZoneReplacement);
        let observation = trial.game().observe(P1);
        let choice = observation.zone_replacement_choice.unwrap();
        assert_eq!(choice.card, Some(named("Progenitus")));
        assert_eq!(
            choice.prior_public_choices,
            [ZoneReplacementPickView {
                object: subjects[1],
                player: P1,
                effect: ZoneReplacementKind::Exile,
            }]
        );
        assert_eq!(observation.library_cast_look.unwrap().cards.len(), 3);
        assert_eq!(
            trial
                .game()
                .observe(P0)
                .library_cast_look
                .unwrap()
                .cards
                .len(),
            3
        );
        trial.act(Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::RevealShuffle,
        });

        assert_eq!(trial.kind(), K::Priority);
        assert_eq!(trial.game().object_view(subjects[0].card).zone, Zone::Exile);
        assert_eq!(trial.game().object_view(subjects[1].card).zone, Zone::Exile);
        assert_eq!(
            trial.game().object_view(subjects[2].card).zone,
            Zone::Library
        );
        for player in [P0, P1] {
            assert!(trial.game().observe(player).library_cast_look.is_none());
        }
    }
    audit.check(&[K::ZoneReplacement]);
}
