//! Controller-wide nonmana reductions, payment boundaries and timing.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ONE: Mana = [0, 0, 0, 0, 0, 1];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const BLACK: Mana = [0, 0, 1, 0, 0, 0];
const DRAW: &[Instruction] = &[Instruction::Draw(PlayerSet::Controller, 1)];

const REDUCER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::ControllerNonmanaActivationReduction {
                generic: 2,
                leave_one_mana: true,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const THREE: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    cycling: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost {
        generic: 3,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: DRAW,
    sorcery: false,
    once_per_turn: false,
};
const MULTI: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        THREE,
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            cycling: true,
            cost: ActivationCost {
                discard: true,
                ..THREE.cost
            },
            ..THREE
        },
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            cost: ActivationCost {
                exile_self: true,
                ..THREE.cost
            },
            ..THREE
        },
        ActivatedAbility {
            origin: ActivationOrigin::OpponentBattlefieldAsSorcery,
            sorcery: true,
            ..THREE
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 0,
                tap: true,
                ..ActivationCost::ZERO
            },
            ..THREE
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: GREEN,
                generic: 2,
                ..THREE.cost
            },
            ..THREE
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..THREE.cost
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(BLACK))],
            ..THREE
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 5,
                ..THREE.cost
            },
            ..THREE
        },
    ],
    ..CardRules::EMPTY
};

fn begin(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

#[test]
fn nonmana_floor_uses_activator_for_cycling_graveyard_and_opponent_activations() {
    let _scope =
        fixture_rules::activate(&[(Card::GoblinPiker, &REDUCER), (Card::HillGiant, &MULTI)]);
    for p in [Player::P0, Player::P1] {
        for (ability, owner, zone) in [
            (0, p, Zone::Battlefield),
            (1, p, Zone::Hand),
            (2, p, Zone::Graveyard),
            (3, p.other(), Zone::Battlefield),
        ] {
            let mut game = scenario(p);
            let source = spawn(&mut game, owner, Card::HillGiant, zone);
            let provider = spawn(&mut game, p.other(), Card::GoblinPiker, Zone::Battlefield);
            game.state.players[p.index()].mana = ONE;
            let start = begin(source, ability);
            reject(&mut game, start.clone());
            game.record_control(game.object_ref(provider), p, None);
            let mut stripped = game.clone();
            stripped.remove_abilities_exact(
                &[game.object_ref(provider)],
                game.object_ref(provider),
                p,
                AnimationDuration::EndOfTurn,
            );
            reject(&mut stripped, start.clone());
            let mut empty = game.clone();
            empty.state.players[p.index()].mana = [0; 6];
            reject(&mut empty, start.clone());
            act(&mut game, start);
            assert_eq!(game.mana_payment_domain().unwrap().generic, 1);
            pay(&mut game);
            assert_eq!(game.state.players[p.index()].mana, [0; 6]);
            if ability == 1 {
                assert_eq!(game.object_view(source).zone, Zone::Graveyard);
                assert_eq!(game.state.players[p.index()].cards_discarded_this_turn, 1);
            } else if ability == 2 {
                assert_eq!(game.object_view(source).zone, Zone::Exile);
            }
            settle(&mut game);
            assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
        }
    }
}

#[test]
fn capped_reductions_stack_but_exclude_mana_abilities_and_preserve_colored_minima() {
    let _scope =
        fixture_rules::activate(&[(Card::GoblinPiker, &REDUCER), (Card::HillGiant, &MULTI)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    game.state.players[p.index()].mana = ONE;
    reject(&mut game, begin(source, 7));
    spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    let mana = |payment| Action::ActivateMana {
        card: source,
        ability: 6,
        production: BLACK,
        payment,
        counter_payment: Counters::default(),
    };
    reject(&mut game, mana(ONE));
    reject(
        &mut game,
        Action::AnnounceMana {
            card: source,
            ability: 6,
            production: BLACK,
            counter_payment: Counters::default(),
        },
    );
    let mut full = game.clone();
    full.state.players[p.index()].mana[5] = 3;
    act(&mut full, mana([0, 0, 0, 0, 0, 3]));
    assert_eq!(full.state.players[p.index()].mana, BLACK);
    assert!(full.state.stack.is_empty());

    let mut no_mana = game.clone();
    no_mana.state.players[p.index()].mana = [0; 6];
    reject(&mut no_mana, begin(source, 7));
    act(&mut no_mana, begin(source, 4));
    pay(&mut no_mana);
    assert!(no_mana.object_view(source).tapped);
    settle(&mut no_mana);
    assert_eq!(no_mana.state.players[p.index()].cards_drawn_this_turn, 1);

    reject(&mut game, begin(source, 5));
    let mut green = game.clone();
    green.state.players[p.index()].mana = GREEN;
    act(&mut green, begin(source, 5));
    assert_eq!(green.mana_payment_domain().unwrap().generic, 0);
    pay(&mut green);
    assert_eq!(green.state.players[p.index()].mana, [0; 6]);

    act(&mut game, begin(source, 7));
    assert_eq!(game.mana_payment_domain().unwrap().generic, 1);
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
}

const HYBRID: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            mana_component: true,
            colored: BLACK,
            alternatives: &[ManaCost {
                colored: GREEN,
                generic: 0,
            }],
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    kinds: 1,
                    other: true,
                    keywords: Keywords::NONE,
                    nonland: false,
                    source_only: false,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        sorcery: true,
        program: &[
            Instruction::ActivationX,
            Instruction::SearchCreaturesUpToChosenX(SearchSpec {
                filter: SearchFilter::Creature,
                maximum: 1,
                destination: SearchDestination::Battlefield,
                tapped: false,
                reveal: false,
            }),
        ],
        ..THREE
    }],
    ..CardRules::EMPTY
};

#[test]
fn variable_hybrid_tap_and_other_sacrifice_have_one_locked_total_and_private_search() {
    let _scope =
        fixture_rules::activate(&[(Card::GoblinPiker, &REDUCER), (Card::GrizzlyBears, &HYBRID)]);
    let p = Player::P0;
    for (cost, color) in [BLACK, GREEN].into_iter().enumerate() {
        let mut game = scenario(p);
        let source = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
        let foreign = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
        let start = begin(source, 0);
        game.state.players[p.index()].mana = color;
        reject(&mut game, start.clone());
        let helper = spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
        let find = spawn(&mut game, p, Card::GoblinPiker, Zone::Library);
        let expensive = spawn(&mut game, p, Card::HillGiant, Zone::Library);
        let mut off = game.clone();
        off.state.active = p.other();
        reject(&mut off, start.clone());
        let mut sick = game.clone();
        sick.state.objects[source as usize].summoning_sick = true;
        reject(&mut sick, start.clone());
        let mut wrong = game.clone();
        wrong.state.players[p.index()].mana = ONE;
        reject(&mut wrong, start.clone());
        act(&mut game, start);
        assert_eq!(
            game.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 0,
                maximum: 2
            }]
        );
        reject(&mut game, Action::ChooseX { value: 3 });
        act(&mut game, Action::ChooseX { value: 2 });
        reject(
            &mut game,
            Action::ChooseActivationCost {
                cost: 1 - cost as u16,
            },
        );
        act(
            &mut game,
            Action::ChooseActivationCost { cost: cost as u16 },
        );
        for id in [source, foreign] {
            let object = game.object_ref(id);
            reject(&mut game, Action::ChooseAdditionalCost { object });
        }
        let action = Action::ChooseAdditionalCost {
            object: game.object_ref(helper),
        };
        let mut indexed = game.clone();
        let saved = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        indexed.apply_index(p, game.revision(), index).unwrap();
        act(&mut game, action.clone());
        assert_eq!(indexed.snapshot(), game.snapshot());
        indexed.restore(&saved).unwrap();
        act(&mut indexed, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
        pay(&mut game);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        assert!(game.object_view(source).tapped);
        assert_eq!(game.object_view(helper).zone, Zone::Graveyard);
        assert_eq!(game.state.stack.last().unwrap().x, Some(2));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(
            game.observe(p.other())
                .objects
                .iter()
                .all(|obj| obj.id != find)
        );
        reject(&mut game, Action::ChooseSearch { card: expensive });
        let mut failed = game.clone();
        act(&mut failed, Action::FinishSearch);
        settle(&mut failed);
        assert_eq!(failed.object_view(find).zone, Zone::Library);
        act(&mut game, Action::ChooseSearch { card: find });
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(&mut game, Action::FinishSearch);
        }
        settle(&mut game);
        assert!(game.on_battlefield(find));
    }
}

#[test]
fn power_limit_is_checked_only_at_activation() {
    const LAND: CardRules = CardRules {
        effect: Effect::Land,
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..THREE.cost
            },
            guard: ActivationGuard::StatAtLeast {
                value: StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                },
                minimum: 1,
            },
            ..THREE
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::Island, &LAND)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let land = spawn(&mut game, p, Card::Island, Zone::Battlefield);
    let other = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    game.add_counter(other, CounterKind::PlusOne, 1);
    let own = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    let start = begin(land, 0);
    reject(&mut game, start.clone());
    game.add_counter(own, CounterKind::PlusOne, 1);
    act(&mut game, start);
    pay(&mut game);
    game.move_object(own, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    assert!(game.object_view(land).tapped);
}
