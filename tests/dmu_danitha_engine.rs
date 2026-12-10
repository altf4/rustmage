//! Private mixed-zone deployment attaches to the exact resolving trigger source.
mod support;

use rustmage::Card;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use support::*;

const DEPLOYER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::MayDeployAttachmentToSource],
    }],
    ..CardRules::EMPTY
};
const OBSERVE_ATTACHMENT: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::SelfEnters,
    targets: TargetPlan::NONE,
    program: &[Instruction::TapAttached],
};
const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[OBSERVE_ATTACHMENT],
    ..CardRules::EMPTY
};
const AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    triggers: &[OBSERVE_ATTACHMENT],
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    ..CardRules::EMPTY
};
const CHOOSING_AURA: CardRules = CardRules {
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureTypes(&["Bird", "Bear"])),
        ..CardExtras::EMPTY
    },
    ..AURA
};

fn enter_source(game: &mut Game, player: Player) -> ObjectRef {
    let source = spawn(game, player, Card::GrizzlyBears, Zone::Hand);
    cast(game, source, None);
    pass_pair(game);
    assert!(game.on_battlefield(source));
    assert_eq!(game.state.stack.len(), 1);
    game.object_ref(source)
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn pick(object: ObjectRef) -> Action {
    Action::ChooseEffectObject { object }
}

#[test]
fn hand_and_graveyard_choices_attach_as_the_card_enters_without_targeting() {
    let aura = Card::from_name("Ethereal Armor").unwrap();
    let bow = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &DEPLOYER),
        (aura, &AURA),
        (bow, &EQUIPMENT),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let hand = spawn(&mut game, player, aura, Zone::Hand);
        let graveyard = spawn(&mut game, player, bow, Zone::Graveyard);
        let rival = spawn(&mut game, opponent, aura, Zone::Graveyard);
        let invalid = put(&mut game, player, "Candy Trail", Zone::Graveyard);
        let source = enter_source(&mut game, player);
        game.change_controller(source, opponent);
        game.state.objects[source.card as usize].gained_keywords = Keywords::HEXPROOF;
        pass_pair(&mut game);

        let hand = game.object_ref(hand);
        let graveyard = game.object_ref(graveyard);
        assert_eq!(game.actor(), Some(player));
        assert_eq!(
            game.observe(player).effect_choice.unwrap().candidates,
            [hand, graveyard]
        );
        assert_eq!(
            game.observe(opponent).effect_choice.unwrap().candidates,
            [graveyard]
        );
        for card in [rival, invalid] {
            let object = game.object_ref(card);
            reject(&mut game, pick(object));
        }
        let old = ObjectRef {
            generation: hand.generation + 1,
            ..hand
        };
        reject(&mut game, pick(old));

        let mut declined = game.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        assert_eq!(declined.object_view(hand.card).zone, Zone::Hand);
        assert_eq!(declined.object_view(graveyard.card).zone, Zone::Graveyard);

        let saved = game.snapshot();
        let mut indexed = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == pick(hand))
            .unwrap();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, pick(hand));
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_eq!(game.object_view(hand.card).attached_to, Some(source));
        assert_eq!(game.object_view(hand.card).controller, player);
        assert_eq!(
            game.state.stack.last().unwrap().source_attachment,
            Some(source)
        );
        settle(&mut game);
        assert!(game.object_view(source.card).tapped);

        indexed.restore(&saved).unwrap();
        act(&mut indexed, pick(graveyard));
        assert_eq!(
            indexed.object_view(graveyard.card).attached_to,
            Some(source)
        );
        assert_eq!(indexed.object_view(hand.card).zone, Zone::Hand);
        assert_eq!(
            indexed.state.stack.last().unwrap().source_attachment,
            Some(source)
        );
        settle(&mut indexed);
        assert!(indexed.object_view(source.card).tapped);
    }
}

#[test]
fn a_reentered_or_protected_source_never_causes_attachment_to_a_different_recipient() {
    let aura = Card::from_name("Ethereal Armor").unwrap();
    let bow = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &DEPLOYER),
        (aura, &AURA),
        (bow, &EQUIPMENT),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let hand = spawn(&mut game, player, aura, Zone::Hand);
    let graveyard = spawn(&mut game, player, bow, Zone::Graveyard);
    let fallback = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let source = enter_source(&mut game, player);
    let mut reincarnated = game.clone();
    reincarnated.move_object(source.card, Zone::Exile);
    reincarnated.move_objects_raw(&[source.card], Zone::Battlefield);
    assert_ne!(reincarnated.object_ref(source.card), source);
    game.state.objects[source.card as usize].gained_keywords = Keywords::PROTECTION_EVERYTHING;

    for mut branch in [game, reincarnated] {
        pass_pair(&mut branch);
        let hand_object = branch.object_ref(hand);
        reject(&mut branch, pick(hand_object));
        let bow = branch.object_ref(graveyard);
        act(&mut branch, pick(bow));
        assert!(branch.on_battlefield(graveyard));
        assert_eq!(branch.object_view(graveyard).attached_to, None);
        assert_eq!(branch.object_view(hand).zone, Zone::Hand);
        assert_eq!(branch.state.stack.last().unwrap().source_attachment, None);
        settle(&mut branch);
        assert!(!branch.object_view(fallback).tapped);
        assert!(!branch.object_view(source.card).tapped);
    }
}

#[test]
fn an_aura_with_a_stale_specified_attachment_stays_in_its_original_zone() {
    let aura = Card::from_name("Ethereal Armor").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &DEPLOYER), (aura, &CHOOSING_AURA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let card = spawn(&mut game, player, aura, Zone::Graveyard);
    put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let source = enter_source(&mut game, player);
    pass_pair(&mut game);
    let object = game.object_ref(card);
    act(&mut game, pick(object));
    let choose_bird = Action::ChooseEntryValue {
        value: EntryChoiceValue::CreatureType(CreatureType::from_name("Bird").unwrap()),
    };
    assert!(game.legal_actions().contains(&choose_bird));
    game.move_objects_raw(&[source.card], Zone::Exile);
    act(&mut game, choose_bird);
    settle(&mut game);
    assert_eq!(game.object_ref(card), object);
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    assert_eq!(game.object_view(card).attached_to, None);
}
