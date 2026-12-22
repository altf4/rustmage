//! Committed attachment events and exact attachment-duration control.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const CONTROL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledAuraAttachesToOpponentNonland,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainControlWhileEventAuraAttached],
    }],
    ..CardRules::EMPTY
};
const AURA_COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 32,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesAttachedToCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        program: &[Instruction::AttachSource],
        sorcery: true,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn attachment_packet(game: &mut Game, observer: CardId) -> SpellView {
    for _ in 0..12 {
        if let Some(item) = game.state.stack.last().filter(|item| {
            matches!(item.kind, StackKind::TriggeredAbility { .. })
                && item.source.is_some_and(|source| source.id == observer)
        }) {
            return item.clone();
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("attachment trigger did not reach the stack");
}

#[test]
fn a_committed_aura_attachment_steals_an_exact_recipient_for_its_duration() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CONTROL)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let observer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let recipient = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut game, player, "Pacifism", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(recipient)));
    let packet = attachment_packet(&mut game, observer);
    assert!(packet.targets.is_empty());
    let event = packet.attachment_trigger.unwrap();
    assert_eq!(event.grantor, game.object_ref(aura));
    assert_eq!(event.recipient, game.object_ref(recipient));
    assert_eq!(game.object_view(recipient).controller, other);

    let mut lost_attachment = game.clone();
    lost_attachment.move_object(aura, Zone::Graveyard);
    settle(&mut lost_attachment);
    assert_eq!(lost_attachment.object_view(recipient).controller, other);

    game.record_control(event.grantor, other, None);
    game.move_object(observer, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(aura).controller, other);
    assert_eq!(game.object_view(recipient).controller, player);
    let saved = game.snapshot();
    game.move_object(aura, Zone::Graveyard);
    assert_eq!(game.object_view(recipient).controller, other);
    game.restore(&saved).unwrap();
    assert_eq!(game.object_view(recipient).controller, player);
}

#[test]
fn aura_copy_entering_attached_can_steal_and_costlier_recipients_cannot() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &CONTROL),
        (Card::Divination, &AURA_COPY),
    ]);
    let player = Player::P1;
    let other = player.other();
    let mut game = scenario(player);
    let observer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let recipient = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
    let costly = put(&mut game, other, "Hill Giant", Zone::Battlefield);
    let original = put(&mut game, player, "Pacifism", Zone::Hand);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, original, Some(Target::Card(observer)));
    settle(&mut game);
    assert_eq!(game.object_view(observer).controller, player);
    let mut costly_branch = game.clone();

    for (game, target) in [(&mut game, recipient), (&mut costly_branch, costly)] {
        cast(game, spell, Some(Target::Card(original)));
        act(game, Action::Pass);
        act(game, Action::Pass);
        let object = game.object_ref(target);
        act(game, Action::ChooseAuraAttachment { object });
        if target == recipient {
            let packet = attachment_packet(game, observer);
            let event = packet.attachment_trigger.unwrap();
            assert!(game.object_view(event.grantor.card).is_token());
            assert_eq!(event.recipient, object);
        }
        settle(game);
    }
    assert_eq!(game.object_view(recipient).controller, player);
    assert_eq!(costly_branch.object_view(costly).controller, other);
}

#[test]
fn equipment_triggers_only_when_its_exact_attachment_changes() {
    let bow = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(bow, &EQUIPMENT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let equipment = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    for (target, triggers) in [(first, true), (first, false), (second, true)] {
        act(
            &mut game,
            Action::AnnounceActivate {
                card: equipment,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        if triggers {
            let packet = attachment_packet(&mut game, equipment);
            let event = packet.attachment_trigger.unwrap();
            assert_eq!(event.grantor, game.object_ref(equipment));
            assert_eq!(event.recipient, game.object_ref(target));
        }
        settle(&mut game);
    }
    assert_eq!(game.state.players[player.index()].life, 22);
}

fn battle_attachment_recipe(card: Card) -> CopyRecipe {
    let battle = Card::from_name("@fixture/siege-front").unwrap();
    let mut recipe = CopyRecipe::new(card);
    recipe.overrides = Some(CopyOverrides {
        kinds: Some(card.kind_mask() | battle.kind_mask()),
        ..CopyOverrides::NONE
    });
    recipe
}

#[test]
fn battle_attachment_equipment_pays_for_equip_without_attaching_or_triggering() {
    let bow = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(bow, &EQUIPMENT)]);
    let player = Player::P0;
    let mut root = scenario(player);
    let source = put(&mut root, player, "Short Bow", Zone::Battlefield);
    let target = put(&mut root, player, "Bear Cub", Zone::Battlefield);
    let mana_before: u32 = root.state.players[player.index()].mana.iter().sum();
    for is_battle in [false, true] {
        let mut game = root.clone();
        if is_battle {
            let object = game.object_ref(source);
            game.apply_temporary_copy(
                object,
                battle_attachment_recipe(bow),
                CopyDeadline::EndOfTurn,
            );
            game.add_counter(source, CounterKind::Defense, 2);
        }
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        settle(&mut game);

        let mana_after: u32 = game.state.players[player.index()].mana.iter().sum();
        assert_eq!(mana_after, mana_before - 1);
        let equipment = game.object_view(source);
        assert_eq!(equipment.zone, Zone::Battlefield);
        assert_eq!(
            equipment.attached_to,
            (!is_battle).then_some(game.object_ref(target))
        );
        assert_eq!(
            game.state.players[player.index()].life,
            if is_battle { 20 } else { 21 }
        );
    }
}

#[test]
fn battle_attachment_aura_copy_cannot_enter_with_or_without_a_preselected_target() {
    let player = Player::P1;
    let mut root = scenario(player);
    let entrant = put(&mut root, player, "Grizzly Bears", Zone::Exile);
    let recipient = put(&mut root, player, "Bear Cub", Zone::Battlefield);
    let aura = Card::from_name("Pacifism").unwrap();
    let recipient = root.object_ref(recipient);
    let goal = FundingGoal {
        actor: player,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    for recipe in [CopyRecipe::new(aura), battle_attachment_recipe(aura)] {
        let is_battle = recipe != CopyRecipe::new(aura);
        for preselected in [false, true] {
            let mut game = root.clone();
            let mut movement = game.entry_move(entrant, Zone::Battlefield, false);
            entry_copies::apply_blueprint(&mut movement, recipe);
            movement.attachment = preselected.then_some(recipient);
            let zone = if is_battle {
                Zone::Exile
            } else {
                Zone::Battlefield
            };
            let attachment = (!is_battle).then_some(recipient);

            let mut funding = FundingState::from_game(&game, &goal);
            // Entry projection retains attachment candidates with no mana abilities.
            funding.prepare_entry_projection();
            let mut projected = Vec::new();
            let attachment_choice = (!preselected && !is_battle)
                .then_some(Action::ChooseAuraAttachment { object: recipient });
            funding.after_entries(
                vec![movement.clone()],
                attachment_choice.as_slice(),
                &mut |next| {
                    let object = next.object(entrant);
                    projected.push((object.zone, object.attached_to));
                    false
                },
            );
            assert_eq!(
                projected,
                [(zone, attachment)],
                "battle: {is_battle}, preselected: {preselected}"
            );
            game.stage_entries(vec![movement], None);
            assert_eq!(game.advance_entries(), !preselected && !is_battle);
            if !preselected && !is_battle {
                act(
                    &mut game,
                    Action::ChooseAuraAttachment { object: recipient },
                );
            }
            settle(&mut game);
            let actual = game.object_view(entrant);
            assert_eq!((actual.zone, actual.attached_to), (zone, attachment));
            if is_battle {
                assert_eq!(actual.reference, root.object_ref(entrant));
            }
        }
    }
}

const ATTACHED_COPY: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesAttachedToCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyUntilDetachedFromLinkedExile],
    }],
    ..EQUIPMENT
};

#[test]
fn linked_creature_copy_ends_at_the_first_detachment() {
    let bow = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(bow, &ATTACHED_COPY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let subject = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let hill = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let hawk = put(
        &mut game,
        player.other(),
        "Healer's Hawk",
        Zone::Battlefield,
    );
    let [equipment, subject, hill, hawk] =
        [source, subject, hill, hawk].map(|id| game.object_ref(id));
    game.exile_objects_until_source_leaves(equipment, &[hill, hawk]);
    let hill = game.object_ref(hill.card);
    let hawk = game.object_ref(hawk.card);
    assert!(game.attach_equipment(equipment, subject));
    game.give_priority();
    game.prepare_triggers();
    let old = attachment_packet(&mut game, source)
        .attachment_trigger
        .unwrap();
    assert!(game.unattach(equipment));
    assert!(game.attach_equipment(equipment, subject));
    assert!(!game.exact_attachment_event_is_live(&old));
    let new = game
        .state
        .pending_triggers
        .last()
        .unwrap()
        .attachment_trigger
        .as_deref()
        .unwrap();
    assert_ne!(new.origin, old.origin);
    assert!(game.exact_attachment_event_is_live(new));
    // Resolve the new attachment first, then the obsolete pending trigger.
    game.give_priority();
    game.prepare_triggers();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::ChooseLinkedExile { object: hawk });
    assert_eq!(game.object_view(subject.card).card.name(), "Healer's Hawk");
    settle(&mut game);
    assert_eq!(game.object_view(subject.card).card.name(), "Healer's Hawk");

    let saved = game.snapshot();
    assert!(game.unattach(equipment));
    assert_eq!(game.object_view(subject.card).card.name(), "Grizzly Bears");
    game.restore(&saved).unwrap();
    assert_eq!(game.object_view(subject.card).card.name(), "Healer's Hawk");
    game.move_object(hawk.card, Zone::Graveyard);
    assert_eq!(game.object_view(subject.card).card.name(), "Healer's Hawk");
    game.move_object(source, Zone::Graveyard);
    assert_eq!(game.object_view(subject.card).card.name(), "Grizzly Bears");
    assert_eq!(game.object_view(hill.card).zone, Zone::Battlefield);
}
