use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const LIFE_EQUIP: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::Single(TargetSpec::one(TargetRule::creature_you_control())),
    program: &[Instruction::EquipPayLifeForHand, Instruction::AttachSource],
    sorcery: true,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        LIFE_EQUIP,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AttachSource],
            ..LIFE_EQUIP
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::GrowEquippedOrControlledNamedByHand("Vecna"),
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                kinds: 1,
                keywords: Keywords::NONE,
                source_only: false,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 1,
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};
const FREE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::FirstEquipZeroCost {
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

const ATTACK_GRANT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MaySacrificeAttachmentGrantor { skip_if_unpaid: 1 },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
            program: &[Instruction::Damage(1)],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn offering_equipment_on_attack_creates_a_targeted_ability_from_the_attacker() {
    let gear = Card::from_name("Short Bow").unwrap();
    let _fixture = fixture_rules::activate(&[(gear, &ATTACK_GRANT)]);
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let attacker = put(&mut g, player, "Healer's Hawk", Zone::Battlefield);
        let original = g.object_ref(attacker);
        let a = spawn(&mut g, player, gear, Zone::Battlefield);
        let b = spawn(&mut g, player, gear, Zone::Battlefield);
        for id in [a, b] {
            assert!(g.attach_equipment(g.object_ref(id), original));
        }
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        act(&mut g, Action::Attack { card: attacker });
        act(&mut g, Action::FinishAttackers);
        while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut g, |action| matches!(action, Action::PutTrigger { .. }));
        }
        assert_eq!(g.state.stack.len(), 2);
        let offered = g
            .state
            .stack
            .last()
            .unwrap()
            .attachment_trigger
            .as_ref()
            .unwrap()
            .grantor;
        let other = if offered.card == a { b } else { a };
        g.move_object(attacker, Zone::Graveyard);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        let unoffered = g.object_ref(other);
        reject(&mut g, Action::Sacrifice { object: unoffered });
        act(&mut g, Action::Sacrifice { object: offered });
        assert_eq!(g.state.players[player.other().index()].life, 20);
        assert_eq!(g.object_view(offered.card).zone, Zone::Graveyard);
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        let reflexive = g.state.stack.last().unwrap();
        assert_eq!(reflexive.source.unwrap().object, original);
        assert_eq!(reflexive.targets.len(), 1);
        for _ in 0..2 {
            act(&mut g, Action::Pass);
        }
        assert_eq!(g.state.players[player.other().index()].life, 19);
        assert_eq!(g.state.players[player.index()].life, 21);
        for _ in 0..2 {
            act(&mut g, Action::Pass);
        }
        act(&mut g, Action::DeclineEffectPayment);
        assert!(g.on_battlefield(other));
        assert!(g.state.stack.is_empty());
    }
}
fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

#[test]
fn an_equipment_attack_trigger_remembers_the_defending_player_after_its_source_leaves() {
    const DRAIN: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::EquippedAttacksAlone,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::EventPlayer, 2),
                Instruction::GainLife(PlayerSet::Controller, 2),
            ],
        }],
        ..CardRules::EMPTY
    };
    let gear = Card::from_name("Short Bow").unwrap();
    let _fixture = fixture_rules::activate(&[(gear, &DRAIN)]);
    for attacker in [Player::P0, Player::P1] {
        let defender = attacker.other();
        for owner in [attacker, defender] {
            let mut g = scenario(attacker);
            let bearer = put(&mut g, attacker, "Grizzly Bears", Zone::Battlefield);
            let equipment = spawn(&mut g, owner, gear, Zone::Battlefield);
            assert!(g.attach_equipment(g.object_ref(equipment), g.object_ref(bearer)));
            g.state.step = Step::Attackers;
            g.state.pending = Pending::Attackers;
            act(&mut g, Action::Attack { card: bearer });
            act(&mut g, Action::FinishAttackers);
            assert_eq!(g.state.stack.len(), 1);
            let checkpoint = g.snapshot();
            for depart in [true, false] {
                g.restore(&checkpoint).unwrap();
                if depart {
                    g.move_object(equipment, Zone::Graveyard);
                    g.move_object(bearer, Zone::Graveyard);
                }
                settle(&mut g);
                for (i, p) in g.state.players.iter().enumerate() {
                    assert_eq!(p.life_lost_this_turn, u128::from(i == defender.index()) * 2);
                    assert_eq!(p.life_gained_this_turn, u128::from(i == owner.index()) * 2);
                    assert_eq!(
                        p.life,
                        20 + 2 * i128::from(i == owner.index())
                            - 2 * i128::from(i == defender.index())
                    );
                }
            }
        }
    }
}
fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

#[test]
fn hand_life_is_an_exact_equip_cost_and_the_first_free_route_replaces_it() {
    let gear = Card::from_name("Short Bow").unwrap();
    let lord = Card::from_name("Bear Cub").unwrap();
    let _fixture = fixture_rules::activate(&[(gear, &EQUIPMENT), (lord, &FREE)]);
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        g.state.players[player.index()].mana = [0; 6];
        g.state.players[player.index()].life = 3;
        let equipment = spawn(&mut g, player, gear, Zone::Battlefield);
        let creature = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut g, player.other(), "Grizzly Bears", Zone::Battlefield);
        let mut empty = g.clone();
        act(&mut empty, activate(equipment, 0));
        act(&mut empty, target(creature));
        pay(&mut empty);
        settle(&mut empty);
        assert_eq!(empty.state.players[player.index()].life, 3);
        assert_eq!(
            empty.object_view(equipment).attached_to,
            Some(empty.object_ref(creature))
        );

        for _ in 0..2 {
            put(&mut g, player, "Forest", Zone::Hand);
        }
        let mut paid = g.clone();
        reject(&mut paid, activate(equipment, 1));
        act(&mut paid, activate(equipment, 0));
        reject(&mut paid, target(enemy));
        act(&mut paid, target(creature));
        put(&mut paid, player, "Forest", Zone::Hand);
        act(&mut paid, Action::BeginOrderedCosts);
        for clause in [CastCostClause::Life(2), CastCostClause::Mana] {
            let index = paid
                .state
                .announcing
                .as_ref()
                .unwrap()
                .cast_costs
                .as_ref()
                .unwrap()
                .clauses
                .iter()
                .position(|row| row.clause == clause)
                .unwrap() as u16;
            act(&mut paid, Action::ChooseCastCost { clause: index });
        }
        pay(&mut paid);
        settle(&mut paid);
        assert_eq!(paid.state.players[player.index()].life, 1);
        assert_eq!(
            paid.object_view(equipment).attached_to,
            Some(paid.object_ref(creature))
        );

        g.state.players[player.index()].life = 1;
        reject(&mut g, activate(equipment, 0));
        spawn(&mut g, player, lord, Zone::Battlefield);
        act(&mut g, activate(equipment, 0));
        let costs = g.observe(player).cost_choices;
        assert_eq!(costs.len(), 1);
        assert_eq!(
            costs[0].activation_route,
            Some(ActivationCostRoute::FirstEquipZero)
        );
        act(
            &mut g,
            Action::ChooseActivationCost {
                cost: costs[0].index,
            },
        );
        act(&mut g, target(creature));
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.state.players[player.index()].life, 1);
        reject(&mut g, activate(equipment, 0));
    }
}

#[test]
fn combat_choice_uses_the_equipped_creature_or_a_name_under_the_trigger_controllers_control() {
    let gear = Card::from_name("Short Bow").unwrap();
    let _fixture = fixture_rules::activate(&[(gear, &EQUIPMENT)]);
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let equipment = spawn(&mut g, player, gear, Zone::Battlefield);
        let bearer = put(&mut g, player.other(), "Grizzly Bears", Zone::Battlefield);
        assert!(g.attach_equipment(g.object_ref(equipment), g.object_ref(bearer)));
        let other = put(&mut g, player, "Bear Cub", Zone::Battlefield);
        let mut named = Vec::new();
        for controller in [player, player.other()] {
            named.push(g.state.objects.len() as CardId);
            g.stage_copy_creation(
                controller,
                CopyRecipe {
                    overrides: Some(CopyOverrides {
                        name: Some("Vecna"),
                        ..CopyOverrides::NONE
                    }),
                    ..CopyRecipe::new(Card::GrizzlyBears)
                },
                1,
            );
            assert!(!g.advance_entries());
        }
        put(&mut g, player, "Forest", Zone::Hand);
        g.begin_step(Step::BeginCombat);
        g.give_priority();
        put(&mut g, player, "Island", Zone::Hand);
        for _ in 0..6 {
            if matches!(g.state.pending, Pending::EffectChoice { .. }) {
                break;
            }
            choose(&mut g, |a| {
                matches!(a, Action::PutTrigger { .. } | Action::Pass)
            });
        }
        assert!(matches!(g.state.pending, Pending::EffectChoice { .. }));
        for id in [other, named[1]] {
            let object = g.object_ref(id);
            reject(&mut g, Action::ChooseEffectObject { object });
        }
        for id in [bearer, named[0]] {
            let mut branch = g.clone();
            let object = branch.object_ref(id);
            act(&mut branch, Action::ChooseEffectObject { object });
            settle(&mut branch);
            assert_eq!(stats(&branch, id), (4, 4));
            branch.finish_cleanup();
            assert_eq!(stats(&branch, id), (2, 2));
        }
    }
}
