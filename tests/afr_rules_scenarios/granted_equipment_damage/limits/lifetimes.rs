use super::*;

const COPY_GEAR: CardRules = CardRules {
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::ZERO,
            ..EQUIP
        },
        ActivatedAbility {
            cost: ActivationCost::ZERO,
            ..TURN.activated[1]
        },
        ActivatedAbility {
            cost: ActivationCost::ZERO,
            targets: TargetPlan::Single(TargetSpec::one(
                TargetRule::another_nonland_permanent_you_control(),
            )),
            program: &[Instruction::CopyTargetOntoSourceUntilEnd(
                &CopyExceptions::NONE,
            )],
            ..GRANT
        },
    ],
    ..TURN
};
const LIFETIME_GEAR: CardRules = CardRules {
    triggers: LIFETIME.triggers,
    ..COPY_GEAR
};
const PHASE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(
            TargetRule::another_nonland_permanent_you_control(),
        )),
        &[Instruction::PhaseOut(Subject::Targets)],
    ),
    ..CardRules::EMPTY
};

fn setup(gear: Card, prior_copy: bool) -> (Game, CardId, CardId, CardId) {
    let player = Player::P0;
    let mut game = scenario(player);
    let bearer = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let equipment = spawn(&mut game, player, gear, Zone::Battlefield);
    let donor = spawn(&mut game, player, gear, Zone::Battlefield);
    if prior_copy {
        activate(&mut game, equipment, 2, Some(donor));
        assert!(game.object_view(equipment).temporary_copy.is_some());
    }
    next_main(&mut game, player);
    assert!(game.object_view(equipment).temporary_copy.is_none());
    assert_eq!(game.object_view(equipment).card, gear);
    activate(&mut game, equipment, 0, Some(bearer));
    (game, bearer, equipment, donor)
}

fn counter_with_tidebinder(game: &mut Game, ability: u64) -> CardId {
    let opponent = Player::P1;
    let binder = put(game, opponent, "Tishana's Tidebinder", Zone::Hand);
    act(game, Action::Pass);
    for _ in 0..3 {
        let island = put(game, opponent, "Island", Zone::Battlefield);
        act(game, Action::TapMana { card: island });
    }
    cast(game, binder, None);
    passes(game);
    act(
        game,
        Action::ChooseTarget {
            target: Target::Stack(ability),
        },
    );
    settle(game);
    binder
}

#[test]
fn tidebinder_restores_new_provider_grants_but_blanking_only_the_bearer_preserves_the_used_ones() {
    let gear = Card::from_name("Short Bow").unwrap();
    let _fixture = fixture_rules::activate(&[(gear, &COPY_GEAR), (Card::GrizzlyBears, &BEARER)]);
    for prior_copy in [false, true] {
        let (mut root, bearer, equipment, _) = setup(gear, prior_copy);
        activate(&mut root, equipment, 1, Some(bearer));
        let first = hit(&mut root, bearer);
        assert_eq!(first.len(), 4);
        let provider = root.object_ref(equipment);
        let original = check_fragments(&static_origins(&first), provider);
        settle(&mut root);
        assert_eq!(root.state.players[0].life, 24);
        for blank_provider in [false, true] {
            let mut game = root.clone();
            let blanked = if blank_provider { equipment } else { bearer };
            announce_activation(&mut game, blanked, 0, blank_provider.then_some(bearer));
            let activation = game.observe(Player::P0).stack.last().unwrap().id;
            let binder = counter_with_tidebinder(&mut game, activation);
            assert!(!game.printed_abilities_available(blanked));
            assert_eq!(
                game.object_view(equipment).attached_to,
                Some(game.object_ref(bearer))
            );
            if blank_provider {
                assert!(hit(&mut game, bearer).is_empty());
            } else {
                reject(
                    &mut game,
                    Action::AnnounceActivate {
                        card: bearer,
                        ability: 0,
                        counter_payment: Counters::default(),
                    },
                );
            }
            let shock = spawn(&mut game, Player::P0, Card::Shock, Zone::Hand);
            let mountain = put(&mut game, Player::P0, "Mountain", Zone::Battlefield);
            act(&mut game, Action::TapMana { card: mountain });
            cast(&mut game, shock, Some(Target::Card(binder)));
            settle(&mut game);
            assert_eq!(game.object_view(binder).zone, Zone::Graveyard);
            assert!(game.printed_abilities_available(blanked));
            let restored = hit(&mut game, bearer);
            if blank_provider {
                assert_eq!(
                    restored.len(),
                    3,
                    "the separately resolved timed grant remains used"
                );
                assert_ne!(
                    check_fragments(&static_origins(&restored), provider),
                    original
                );
            } else {
                assert!(restored.is_empty());
            }
            settle(&mut game);
            assert_eq!(
                game.state.players[0].life,
                if blank_provider { 27 } else { 24 }
            );
            assert!(hit(&mut game, bearer).is_empty());
        }
    }
}

#[test]
fn phasing_the_bearer_keeps_its_grants_and_acquiring_an_identical_copy_gives_it_new_ones() {
    let gear = Card::from_name("Short Bow").unwrap();
    let _fixture = fixture_rules::activate(&[
        (gear, &LIFETIME_GEAR),
        (Card::GrizzlyBears, &BEARER),
        (Card::GiantGrowth, &PHASE),
    ]);
    for prior_copy in [false, true] {
        let (mut root, bearer, equipment, donor) = setup(gear, prior_copy);
        let provider = root.object_ref(equipment);
        let original = check_fragments(&static_origins(&hit(&mut root, bearer)), provider);
        settle(&mut root);
        for phase_bearer in [true, false] {
            let mut game = root.clone();
            let phase = spawn(&mut game, Player::P0, Card::GiantGrowth, Zone::Hand);
            let forest = put(&mut game, Player::P0, "Forest", Zone::Battlefield);
            act(&mut game, Action::TapMana { card: forest });
            let subject = if phase_bearer { bearer } else { equipment };
            cast(&mut game, phase, Some(Target::Card(subject)));
            settle(&mut game);
            assert_eq!(game.object_view(equipment).zone, Zone::PhasedOut);
            assert_eq!(
                game.object_view(bearer).zone == Zone::PhasedOut,
                phase_bearer
            );
            if !phase_bearer {
                assert!(hit(&mut game, bearer).is_empty());
            }
            next_main(&mut game, Player::P0);
            assert_eq!(
                game.object_view(equipment).attached_to,
                Some(game.object_ref(bearer))
            );
            assert_eq!(game.object_ref(equipment), provider);
            let after_phase = hit(&mut game, bearer);
            if phase_bearer {
                assert!(after_phase.is_empty());
            } else {
                assert_ne!(
                    check_fragments(&static_origins(&after_phase), provider),
                    original
                );
            }
            settle(&mut game);

            activate(&mut game, equipment, 2, Some(donor));
            assert!(game.object_view(equipment).temporary_copy.is_some());
            let copied = check_fragments(&static_origins(&hit(&mut game, bearer)), provider);
            assert_ne!(copied, original);
            settle(&mut game);
            assert!(hit(&mut game, bearer).is_empty());
            next_main(&mut game, Player::P0);
            assert!(game.object_view(equipment).temporary_copy.is_none());
            let printed = check_fragments(&static_origins(&hit(&mut game, bearer)), provider);
            assert_ne!(printed, copied);
        }
    }
}
