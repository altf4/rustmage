//! A library-top look belongs to the exact attached ability's recipient.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const LANTERN: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentLookAtLibraryTop,
            StaticAbilityFragment::AttachmentTrigger(0),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
        targets: TargetPlan::NONE,
        program: &[Instruction::Explore(Subject::Source)],
    }],
    ..CardRules::EMPTY
};
const CAST_TOP: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastFromLibraryTop(
            CastFilter::InstantSorcery,
        )],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn visible(game: &Game, viewer: Player, owner: Player) -> Option<ObjectRef> {
    game.observe(viewer).known_library_top[owner.index()].map(|top| top.object)
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn only_the_live_bearers_controller_gets_the_private_look() {
    let _rules = fixture_rules::activate(&[(named("Short Bow"), &LANTERN)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let own_top = put(&mut game, player, "Shock", Zone::Library);
        let foreign_top = put(&mut game, other, "Opt", Zone::Library);
        let lantern = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let spare = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
        let provider = game.object_ref(lantern);
        let bearer = game.object_ref(creature);
        assert!(visible(&game, player, player).is_none());
        assert!(game.attach_equipment(provider, bearer));
        assert_eq!(
            visible(&game, player, player),
            Some(game.object_ref(own_top))
        );
        assert!(visible(&game, other, player).is_none());

        game.record_control(bearer, other, None);
        assert_eq!(game.actor(), Some(player));
        assert_eq!(
            visible(&game, other, other),
            Some(game.object_ref(foreign_top))
        );
        assert!(visible(&game, player, other).is_none());
        assert!(visible(&game, player, player).is_none());

        game.remove_abilities_exact(&[bearer], provider, other, AnimationDuration::Permanent);
        assert!(visible(&game, other, other).is_none());
        assert!(game.attach_equipment(provider, game.object_ref(spare)));
        assert!(game.attach_equipment(provider, bearer));
        assert_eq!(
            visible(&game, other, other),
            Some(game.object_ref(foreign_top))
        );

        let mut departed = game.clone();
        departed.move_object(creature, Zone::Graveyard);
        departed.move_object(creature, Zone::Battlefield);
        assert_ne!(departed.object_ref(creature), bearer);
        assert!(visible(&departed, other, other).is_none());
        game.remove_abilities_exact(&[provider], bearer, player, AnimationDuration::Permanent);
        assert!(visible(&game, other, other).is_none());
    }
}

#[test]
fn paying_for_the_top_spell_defers_the_next_private_look() {
    let _rules = fixture_rules::activate(&[
        (named("Short Bow"), &LANTERN),
        (named("Bear Cub"), &CAST_TOP),
    ]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut root = scenario(player);
        let lantern = put(&mut root, other, "Short Bow", Zone::Battlefield);
        let bearer = put(&mut root, player, "Bear Cub", Zone::Battlefield);
        let next = put(&mut root, player, "Opt", Zone::Library);
        let top = put(&mut root, player, "Shock", Zone::Library);
        assert!(visible(&root, player, player).is_none());
        assert!(root.attach_equipment(root.object_ref(lantern), root.object_ref(bearer)));
        assert_eq!(visible(&root, player, player), Some(root.object_ref(top)));

        let action = Action::AnnounceCast { card: top };
        let index = root
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let revision = root.revision();
        let saved = root.snapshot();
        let mut raw = root.clone();
        let mut indexed = root.clone();
        drop(root);

        act(&mut raw, action);
        indexed.apply_index(player, revision, index).unwrap();
        assert_eq!(raw.snapshot(), indexed.snapshot());
        for branch in [&mut raw, &mut indexed] {
            assert!(visible(branch, player, player).is_none());
            assert!(visible(branch, other, player).is_none());
            act(
                branch,
                Action::ChooseTarget {
                    target: Target::Player(other),
                },
            );
            reject(branch, Action::PayCosts { payment: [0; 6] });
            assert!(visible(branch, player, player).is_none());
            pay(branch);
            assert_eq!(
                visible(branch, player, player),
                Some(branch.object_ref(next))
            );
            assert!(visible(branch, other, player).is_none());
        }
        assert_eq!(raw.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        assert_eq!(
            visible(&indexed, player, player),
            Some(indexed.object_ref(top))
        );
        assert_eq!(
            indexed.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
    }
}

#[test]
fn a_queued_attack_explores_with_the_bearer_after_the_grantor_leaves() {
    let _rules = fixture_rules::activate(&[(named("Short Bow"), &LANTERN)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let lantern = put(&mut game, other, "Short Bow", Zone::Battlefield);
        let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let top = put(&mut game, player, "Mountain", Zone::Library);
        let provider = game.object_ref(lantern);
        let bearer = game.object_ref(creature);
        assert!(game.attach_equipment(provider, bearer));

        pass_pair(&mut game);
        pass_pair(&mut game);
        act(&mut game, Action::Attack { card: creature });
        act(&mut game, Action::FinishAttackers);
        let trigger = game.state.stack.last().unwrap();
        assert_eq!(trigger.source.unwrap().object, bearer);
        assert_eq!(
            trigger.attachment_trigger.as_ref().unwrap().grantor,
            provider
        );

        game.move_object(lantern, Zone::Graveyard);
        assert!(visible(&game, player, player).is_none());
        settle(&mut game);
        assert_eq!(game.object_view(top).zone, Zone::Hand);
    }
}

const EQUIPMENT_REASSIGNMENT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherControlledEquippedCreatureAttacksOrDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_if(OptionalCondition::EventEquipmentCanAttach, 1),
            Instruction::AttachEventEquipmentToSource,
        ],
    }],
    ..CardRules::EMPTY
};

fn equip(game: &mut Game, equipment: CardId, creature: CardId) {
    assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(creature)));
}

fn declare(game: &mut Game, attackers: &[CardId]) {
    pass_pair(game);
    pass_pair(game);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn one_rhuk_attacks_follow_live_equipment_and_one_decision_moves_the_whole_group() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EQUIPMENT_REASSIGNMENT)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let wearer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let aura_only = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let boots = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
        let bow = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let first = put(&mut game, other, "Goldvein Pick", Zone::Battlefield);
        let second = put(&mut game, other, "Short Bow", Zone::Battlefield);
        let aura = put(&mut game, player, "Ethereal Armor", Zone::Battlefield);
        let source_ref = game.object_ref(source);
        let wearer_ref = game.object_ref(wearer);
        let aura_only_ref = game.object_ref(aura_only);
        game.state.objects[aura as usize].attached_to = Some(aura_only_ref);
        equip(&mut game, boots, source);
        equip(&mut game, bow, wearer);

        declare(&mut game, &[source, wearer, aura_only]);
        assert_eq!(game.state.stack.len(), 1);
        let trigger = &game.state.stack[0];
        assert_eq!(trigger.event_object.as_ref().unwrap().object, wearer_ref);
        assert!(trigger.targets.is_empty());
        equip(&mut game, bow, aura_only);
        equip(&mut game, first, wearer);
        equip(&mut game, second, wearer);
        game.record_control(wearer_ref, other, None);

        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(player));
        let mut decline = game.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        assert_eq!(decline.object_view(first).attached_to, Some(wearer_ref));
        assert_eq!(decline.object_view(second).attached_to, Some(wearer_ref));

        let action = Action::ChooseOptional { accept: true };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let revision = game.revision();
        let checkpoint = game.snapshot();
        let mut indexed = game.clone();
        act(&mut game, action.clone());
        indexed.apply_index(player, revision, index).unwrap();
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.actor(), Some(other));
        for branch in [&mut game, &mut indexed] {
            assert_eq!(branch.object_view(first).attached_to, Some(wearer_ref));
            assert_eq!(branch.object_view(second).attached_to, Some(wearer_ref));
            reject(
                branch,
                Action::ChooseEquipmentAttachment { equipment: None },
            );
            let equipment = branch.object_ref(second);
            act(
                branch,
                Action::ChooseEquipmentAttachment {
                    equipment: Some(equipment),
                },
            );
            assert_eq!(branch.object_view(first).attached_to, Some(source_ref));
            assert_eq!(branch.object_view(second).attached_to, Some(source_ref));
            assert_eq!(branch.object_view(first).controller, other);
            assert_eq!(branch.object_view(boots).attached_to, Some(source_ref));
            assert_eq!(branch.object_view(bow).attached_to, Some(aura_only_ref));
            assert_eq!(branch.object_view(aura).attached_to, Some(aura_only_ref));
        }
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(
            indexed.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
        assert_eq!(indexed.object_view(first).attached_to, Some(wearer_ref));
        assert_eq!(indexed.actor(), Some(player));
    }
}

#[test]
fn one_rhuk_attack_departure_reads_the_latest_equipment_and_rejects_a_new_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EQUIPMENT_REASSIGNMENT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let wearer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let spare = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let original = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    let surviving = put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
    let reentered = put(&mut game, player, "Goldvein Pick", Zone::Battlefield);
    let wearer_ref = game.object_ref(wearer);
    let spare_ref = game.object_ref(spare);
    let exact_source = game.object_ref(source);
    equip(&mut game, original, wearer);
    declare(&mut game, &[wearer]);
    equip(&mut game, original, spare);

    let mut empty = game.clone();
    empty.move_object(wearer, Zone::Exile);
    empty.move_object(wearer, Zone::Battlefield);
    equip(&mut empty, original, wearer);
    pass_pair(&mut empty);
    assert!(
        !empty
            .legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
    );
    assert_eq!(
        empty.object_view(original).attached_to,
        Some(empty.object_ref(wearer))
    );

    equip(&mut game, surviving, wearer);
    equip(&mut game, reentered, wearer);
    game.move_object(wearer, Zone::Exile);
    game.move_object(wearer, Zone::Battlefield);
    assert_ne!(game.object_ref(wearer), wearer_ref);
    equip(&mut game, surviving, spare);
    let previous = game.object_ref(reentered);
    game.move_object(reentered, Zone::Exile);
    game.move_object(reentered, Zone::Battlefield);
    assert_ne!(game.object_ref(reentered), previous);
    equip(&mut game, reentered, wearer);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(surviving).attached_to, Some(exact_source));
    assert_eq!(
        game.object_view(reentered).attached_to,
        Some(game.object_ref(wearer))
    );
    assert_eq!(game.object_view(original).attached_to, Some(spare_ref));
}

#[test]
fn one_rhuk_deaths_look_back_and_resolve_only_for_the_exact_live_source() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EQUIPMENT_REASSIGNMENT)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut start = scenario(player);
        let source = put(&mut start, player, "Grizzly Bears", Zone::Battlefield);
        let wearer = put(&mut start, player, "Bear Cub", Zone::Battlefield);
        let opponent_wearer = put(&mut start, other, "Bear Cub", Zone::Battlefield);
        let spare = put(&mut start, player, "Hill Giant", Zone::Battlefield);
        let boots = put(&mut start, player, "Swiftfoot Boots", Zone::Battlefield);
        let pick = put(&mut start, player, "Goldvein Pick", Zone::Battlefield);
        let bow = put(&mut start, other, "Short Bow", Zone::Battlefield);
        let foreign = put(&mut start, other, "Swiftfoot Boots", Zone::Battlefield);
        let source_ref = start.object_ref(source);
        let wearer_ref = start.object_ref(wearer);
        equip(&mut start, boots, source);
        equip(&mut start, pick, wearer);
        equip(&mut start, bow, wearer);
        equip(&mut start, foreign, opponent_wearer);

        let mut exiled = start.clone();
        put(&mut exiled, player, "Rest in Peace", Zone::Battlefield);
        exiled.move_object(wearer, Zone::Graveyard);
        exiled.prepare_triggers();
        assert!(exiled.state.stack.is_empty());

        let mut together = start.clone();
        together.sacrifice_batch(&[(player, source), (player, wearer), (other, opponent_wearer)]);
        together.prepare_triggers();
        assert_eq!(together.state.stack.len(), 1);
        let trigger = &together.state.stack[0];
        assert_eq!(trigger.source.unwrap().object, source_ref);
        assert_eq!(trigger.event_object.as_ref().unwrap().object, wearer_ref);
        together.move_object(source, Zone::Battlefield);
        assert_ne!(together.object_ref(source), source_ref);
        pass_pair(&mut together);
        assert!(
            !together
                .legal_actions()
                .contains(&Action::ChooseOptional { accept: true })
        );
        assert_eq!(together.object_view(pick).attached_to, None);

        let mut game = start;
        game.sacrifice_batch(&[(other, opponent_wearer), (player, pick), (player, wearer)]);
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(
            game.state.stack[0].event_object.as_ref().unwrap().object,
            wearer_ref
        );
        equip(&mut game, bow, spare);
        pass_pair(&mut game);
        act(&mut game, Action::ChooseOptional { accept: true });
        assert_eq!(game.object_view(bow).attached_to, Some(source_ref));
        assert_eq!(game.object_view(pick).zone, Zone::Graveyard);
        assert_eq!(game.object_view(foreign).attached_to, None);
    }
}
