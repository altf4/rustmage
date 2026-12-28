//! Frozen defending-player decisions and exact single attachment after token replacement.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const DEFENDER_RETURN: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseNonlegendaryGraveyardReturn {
            chooser: PlayerSet::EventPlayer,
            types: &["Vampire"],
            counter: CounterKind::PlusOne,
        }],
    }],
    ..CardRules::EMPTY
};
const MARKED_ELF: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    enters: InitialCounters {
        plus_one: 2,
        ..CardRules::EMPTY.enters
    },
    ..CardRules::EMPTY
};
const TOKEN: Card = Card::DrakeToken;
const TOKEN_EQUIPMENT_WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(1),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CreateTokensScaledRememberEntrants {
                token: TOKEN,
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
            Instruction::MayAttachOneEquipmentToRememberedEntrant,
        ],
        cycling: false,
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
    }],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const CLERIC_TYPE: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Type,
    fragments: &[StaticAbilityFragment::IntrinsicCreatureSubtypes(&[
        "Cleric",
    ])],
}];
const CLERIC: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: CLERIC_TYPE,
    ..CardRules::EMPTY
};
const CLERIC_DEPARTURES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: CLERIC_TYPE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            relation: CastRelation::You,
            subtype: Some("Cleric"),
            subject: DepartureSubject::SelfOrOtherMatching,
            destinations: &[Zone::Graveyard],
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Subtype("Cleric"),
            },
            predicate: &TargetPredicate::ManaValueLessThanEvent { other: false },
        })),
        program: &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn assert_indexed(game: &mut Game, actor: Player, action: Action) {
    let before = game.snapshot();
    let mut indexed = game.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|candidate| candidate == &action)
        .unwrap();
    assert_eq!(
        indexed.apply_index(actor.other(), indexed.revision(), index),
        Err(Error::WrongActor)
    );
    assert_eq!(indexed.snapshot(), before);
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();
    act(game, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
}

#[test]
fn the_frozen_defender_chooses_the_controllers_card_for_exact_staged_return() {
    let attacker = Card::HillGiant;
    let elf = named("Llanowar Elves");
    let _rules = fixture_rules::activate(&[(attacker, &DEFENDER_RETURN), (elf, &MARKED_ELF)]);
    for player in [Player::P0, Player::P1] {
        let defender = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, attacker, Zone::Battlefield);
        let own_elf = spawn(&mut game, player, elf, Zone::Graveyard);
        let own_bear = spawn(&mut game, player, Card::GrizzlyBears, Zone::Graveyard);
        let opposing_elf = spawn(&mut game, defender, elf, Zone::Graveyard);
        let forest = spawn(&mut game, player, Card::Forest, Zone::Graveyard);
        let legendary = put(&mut game, player, "Krenko, Mob Boss", Zone::Graveyard);
        let walker = put(
            &mut game,
            defender,
            "Liliana, Dreadhorde General",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 6);
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        let walker_ref = game.object_ref(walker);
        act(
            &mut game,
            Action::AttackPlaneswalker {
                card: source,
                defender: walker_ref,
            },
        );
        act(&mut game, Action::FinishAttackers);
        assert_eq!(
            game.state.stack.last().unwrap().event_player,
            Some(defender)
        );

        let mut empty = game.clone();
        empty.move_object(own_elf, Zone::Exile);
        empty.move_object(own_bear, Zone::Exile);
        settle(&mut empty);
        assert!(matches!(empty.state.pending, Pending::Priority));
        assert_eq!(empty.object_view(legendary).zone, Zone::Graveyard);

        game.record_control(walker_ref, player, None);
        game.move_object(source, Zone::Hand);
        resolve_top(&mut game);
        assert_eq!(game.actor(), Some(defender));
        let select = |card| Action::SelectGraveyardReturn {
            object: game.object_ref(card),
        };
        let chosen = select(own_elf);
        let alternative = select(own_bear);
        let bad_choices = [opposing_elf, forest, legendary].map(select);
        assert!(game.legal_actions().contains(&alternative));
        for action in bad_choices {
            reject(&mut game, action);
        }
        reject(&mut game, Action::FinishGraveyardReturn);
        assert_indexed(&mut game, defender, chosen);
        assert_eq!(game.object_view(own_bear).zone, Zone::Graveyard);
        let returned = game.object_view(own_elf);
        assert_eq!(returned.zone, Zone::Battlefield);
        assert_eq!(returned.controller, player);
        assert_eq!(returned.counters.plus_one, 3);
        assert!(returned.has_subtype("Elf"));
        assert!(returned.has_subtype("Vampire"));
        assert!(
            game.state
                .attackers
                .iter()
                .all(|attack| attack.card != own_elf)
        );

        game.finish_cleanup();
        assert!(game.object_view(own_elf).has_subtype("Vampire"));
        game.move_object(own_elf, Zone::Exile);
        game.move_object(own_elf, Zone::Battlefield);
        let new_elf = game.object_view(own_elf);
        assert_ne!(new_elf.reference, returned.reference);
        assert!(new_elf.has_subtype("Elf"));
        assert!(!new_elf.has_subtype("Vampire"));
    }
}

#[test]
fn doubled_tokens_offer_one_exact_recipient_and_one_attachment_total() {
    let definition = named("Ajani, Caller of the Pride");
    let _rules = fixture_rules::activate(&[(definition, &TOKEN_EQUIPMENT_WALKER)]);
    let player = Player::P0;
    for doubled in [false, true] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, definition, Zone::Battlefield);
        game.add_counter(source, CounterKind::Loyalty, 4);
        let old_token = spawn(&mut game, player, TOKEN, Zone::Battlefield);
        let equipment = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let other_equipment = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
        let enemy_equipment = put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
        if doubled {
            put(&mut game, player, "Doubling Season", Zone::Battlefield);
        }
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        pay(&mut game);
        assert_eq!(game.counter_count(source, CounterKind::Loyalty), 5);
        let mut no_owned_equipment = game.clone();
        no_owned_equipment.move_object(equipment, Zone::Graveyard);
        no_owned_equipment.move_object(other_equipment, Zone::Graveyard);
        resolve_top(&mut no_owned_equipment);
        assert!(matches!(
            no_owned_equipment.state.pending,
            Pending::Priority
        ));
        assert!(
            no_owned_equipment
                .observe(player)
                .equipment_attachment
                .is_none()
        );

        resolve_top(&mut game);
        let tokens: Vec<_> = game
            .observe(player)
            .objects
            .iter()
            .filter(|object| {
                object.card == TOKEN && object.zone == Zone::Battlefield && object.id != old_token
            })
            .map(|object| object.reference)
            .collect();
        assert_eq!(tokens.len(), if doubled { 2 } else { 1 });

        let recipient = *tokens.last().unwrap();
        if doubled {
            let existing = game.object_ref(old_token);
            reject(
                &mut game,
                Action::ChooseEquipmentRecipient {
                    recipient: existing,
                },
            );
            for &token in &tokens {
                assert!(
                    game.legal_actions()
                        .contains(&Action::ChooseEquipmentRecipient { recipient: token },)
                );
            }
            let mut decline = game.clone();
            act(&mut decline, Action::ChooseOptional { accept: false });
            settle(&mut decline);
            assert_eq!(decline.object_view(equipment).attached_to, None);
            assert_indexed(
                &mut game,
                player,
                Action::ChooseEquipmentRecipient { recipient },
            );
        }

        let attachment = game.observe(player).equipment_attachment.unwrap();
        assert_eq!(attachment.recipient.reference, recipient);
        let expected = [game.object_ref(equipment), game.object_ref(other_equipment)];
        assert_eq!(attachment.candidates, expected);
        let enemy = game.object_ref(enemy_equipment);
        reject(
            &mut game,
            Action::ChooseEquipmentAttachment {
                equipment: Some(enemy),
            },
        );
        let mut decline = game.clone();
        act(
            &mut decline,
            Action::ChooseEquipmentAttachment { equipment: None },
        );
        settle(&mut decline);
        assert_eq!(decline.object_view(equipment).attached_to, None);

        assert_indexed(
            &mut game,
            player,
            Action::ChooseEquipmentAttachment {
                equipment: Some(expected[0]),
            },
        );
        settle(&mut game);
        assert_eq!(game.object_view(equipment).attached_to, Some(recipient));
        assert_eq!(game.object_view(other_equipment).attached_to, None);
        assert_eq!(game.object_view(enemy_equipment).attached_to, None);
        assert!(game.observe(player).equipment_attachment.is_none());
    }
}

#[test]
fn simultaneous_cleric_deaths_keep_separate_strict_last_known_mana_values() {
    let elf = named("Llanowar Elves");
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &CLERIC_DEPARTURES),
        (Card::GrizzlyBears, &CLERIC),
        (elf, &CLERIC),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let dying_ally = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let lower = spawn(&mut game, player, elf, Zone::Graveyard);
    let wrong_owner = spawn(&mut game, player.other(), elf, Zone::Graveyard);
    let wrong_subtype = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let sweep = put(&mut game, player, "Day of Judgment", Zone::Hand);

    // Copying the one-mana Elf changes the battlefield mana value only.
    // The Elf already in the graveyard is equal to the copied value.
    let mut copied = game.clone();
    copied.apply_temporary_copy(
        copied.object_ref(dying_ally),
        CopyRecipe::new(elf),
        temporary_copy::CopyDeadline::EndOfTurn,
    );
    assert_eq!(copied.object_mana_value(dying_ally), 1);
    let removal = put(&mut copied, player, "Murder", Zone::Hand);
    cast(&mut copied, removal, Some(Target::Card(dying_ally)));
    resolve_top(&mut copied);
    assert_eq!(copied.object_mana_value(dying_ally), 2);
    assert!(copied.state.stack.is_empty());
    assert!(matches!(copied.state.pending, Pending::Priority));

    cast(&mut game, sweep, None);
    resolve_top(&mut game);
    let target = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    let mut answered = [false; 2];
    for _ in 0..6 {
        if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        } else if matches!(game.state.pending, Pending::Targets { .. }) {
            for invalid in [source, wrong_owner, wrong_subtype] {
                reject(&mut game, target(invalid));
            }
            assert!(game.legal_actions().contains(&target(lower)));
            let eligible_for_higher = game.legal_actions().contains(&target(dying_ally));
            let slot = usize::from(eligible_for_higher);
            assert!(!answered[slot]);
            answered[slot] = true;
            act(
                &mut game,
                target(if eligible_for_higher {
                    dying_ally
                } else {
                    lower
                }),
            );
        } else {
            break;
        }
    }
    assert_eq!(answered, [true, true]);
    assert_eq!(game.state.stack.len(), 2);

    let mut stale = game.clone();
    stale.move_object(dying_ally, Zone::Exile);
    stale.move_object(dying_ally, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(lower).zone, Zone::Battlefield);
    assert_eq!(stale.object_view(dying_ally).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(lower).zone, Zone::Battlefield);
    assert_eq!(game.object_view(dying_ally).zone, Zone::Battlefield);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
}
