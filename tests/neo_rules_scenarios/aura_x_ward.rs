use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::engine::characteristic_layers::AnimationTypeMode;
use rustmage_core::{cards::*, engine::*};

const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1 | 16,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    })),
    aura: Some(AuraSpec {
        kinds: 1 | 16,
        relation: -1,
        bonus: BONUS,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutXCountersOnAttachedPermanent(
            CounterKind::PlusOne,
        )],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Base,
        fragments: &[StaticAbilityFragment::AttachedCreatureBase(1, 1)],
    }],
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const WARD: &[Instruction] = &[Instruction::CounterUnlessPay {
    cost: ManaCost {
        colored: [0; 6],
        generic: 2,
    },
    subject: CounterSubject::Related,
    exile: false,
    unpaid_skip: 0,
}];
const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: WARD,
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::Ward),
            targets: TargetPlan::NONE,
            program: WARD,
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentTrigger(1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_cast_aura_retains_x_and_its_counter_trigger_can_reach_a_noncreature_host() {
    let aura = Card::from_name("Curious Inquiry").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &AURA)]);
    for player in [Player::P0, Player::P1] {
        for (host_name, creature) in [("Hill Giant", true), ("Broadcast Rambler", false)] {
            let mut game = scenario(player);
            let host = put(&mut game, player.other(), host_name, Zone::Battlefield);
            let original = stats(&game, host);
            let source = spawn(&mut game, player, aura, Zone::Hand);
            act(&mut game, Action::AnnounceCast { card: source });
            act(&mut game, Action::ChooseX { value: 2 });
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(host),
                },
            );
            pay(&mut game);
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            assert_eq!(game.state.stack.last().unwrap().x, Some(2));
            assert_eq!(game.is_creature(host), creature);
            assert!(
                game.object_view(host)
                    .has_subtype(if creature { "Giant" } else { "Vehicle" })
            );
            if creature {
                assert_eq!(stats(&game, host), (1, 1));
            } else {
                assert_eq!(stats(&game, host), original);
            }

            let mut departed = game.clone();
            departed.move_object(source, Zone::Graveyard);
            let mut blinked = departed.clone();
            blinked.move_object(host, Zone::Exile);
            blinked.move_object(host, Zone::Battlefield);
            settle(&mut blinked);
            assert_eq!(blinked.counter_count(host, CounterKind::PlusOne), 0);
            settle(&mut departed);
            assert_eq!(departed.counter_count(host, CounterKind::PlusOne), 2);

            settle(&mut game);
            assert_eq!(game.counter_count(host, CounterKind::PlusOne), 2);
            if !creature {
                game.change_object_form(
                    game.object_ref(host),
                    AnimationSpec {
                        artifact: true,
                        creature_types: AnimationCreatureTypes::Unchanged,
                        base: None,
                        keywords: Keywords::NONE,
                        duration: AnimationDuration::EndOfTurn,
                    },
                    AnimationTypeMode::AddCreature,
                );
            }
            assert_eq!(stats(&game, host), (3, 3));
            game.move_object(source, Zone::Graveyard);
            let (power, toughness) = Card::from_name(host_name)
                .unwrap()
                .vehicle_stats()
                .unwrap_or(original);
            assert_eq!(stats(&game, host), (power + 2, toughness + 2));
        }
    }
}

#[test]
fn ward_on_equipment_and_each_granted_ward_charge_the_opposing_caster_separately() {
    let equipment = Card::from_name("Goldvein Pick").unwrap();
    let _rules = fixture_rules::activate(&[(equipment, &EQUIPMENT)]);
    let caster = Player::P1;
    let defender = caster.other();
    let mut game = scenario(caster);
    let host = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
    let first = spawn(&mut game, defender, equipment, Zone::Battlefield);
    let second = spawn(&mut game, caster, equipment, Zone::Battlefield);
    for source in [first, second] {
        assert!(game.attach_equipment(game.object_ref(source), game.object_ref(host)));
    }
    let mut targeted_equipment = game.clone();
    let removal = put(&mut targeted_equipment, caster, "Disenchant", Zone::Hand);
    cast(&mut targeted_equipment, removal, Some(Target::Card(first)));
    let intrinsic = targeted_equipment.state.stack.last().unwrap();
    assert_eq!(intrinsic.kind, StackKind::TriggeredAbility { ability: 0 });
    assert_eq!(intrinsic.controller, defender);
    assert!(intrinsic.attachment_trigger.is_none());
    assert_eq!(targeted_equipment.state.stack.len(), 2);

    let bounce = put(&mut game, caster, "Unsummon", Zone::Hand);
    cast(&mut game, bounce, Some(Target::Card(host)));
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 3);
    let mut grantors: Vec<_> = game.state.stack[1..]
        .iter()
        .map(|trigger| {
            assert_eq!(trigger.controller, defender);
            trigger.attachment_trigger.as_ref().unwrap().grantor.card
        })
        .collect();
    grantors.sort_unstable();
    assert_eq!(grantors, vec![first, second]);
    for do_pay in [true, false] {
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(caster));
        assert_eq!(
            game.observe(caster)
                .resolution_payment
                .unwrap()
                .cost
                .generic,
            2
        );
        if do_pay {
            choose(&mut game, |action| {
                matches!(action, Action::PayResolutionMana { .. })
            });
        } else {
            act(&mut game, Action::DeclineResolutionMana);
        }
    }
    assert!(game.state.stack.is_empty());
    assert!(game.on_battlefield(host));
    assert_eq!(game.object_view(bounce).zone, Zone::Graveyard);
}
