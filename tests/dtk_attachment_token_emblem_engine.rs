//! Exact attachment, token creation, and command-zone rule paths.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RESTRICTED_EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(0, &[]))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EquipmentRecipientToughnessAtLeast(4)],
    }],
    ..CardRules::EMPTY
};

fn equip(game: &mut Game, source: CardId, recipient: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    settle(game);
}

#[test]
fn equipment_toughness_gate_applies_to_attachment_and_state_based_detachment() {
    let gear_definition = Card::from_name("Inventor's Goggles").unwrap();
    let _rules = fixture_rules::activate(&[(gear_definition, &RESTRICTED_EQUIPMENT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let gear = put(&mut game, player, "Inventor's Goggles", Zone::Battlefield);
    let small = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let large = put(&mut game, player, "Giant Spider", Zone::Battlefield);

    equip(&mut game, gear, large);
    assert_eq!(
        game.object_view(gear).attached_to,
        Some(game.object_ref(large))
    );
    equip(&mut game, gear, small);
    assert_eq!(
        game.object_view(gear).attached_to,
        Some(game.object_ref(large))
    );
    assert!(!game.attach_equipment(game.object_ref(gear), game.object_ref(small)));

    game.add_counter(large, CounterKind::MinusOne, 1);
    game.state_based_actions();
    assert_eq!(game.object_view(large).toughness, 3);
    assert_eq!(game.object_view(large).zone, Zone::Battlefield);
    assert_eq!(game.object_view(gear).zone, Zone::Battlefield);
    assert_eq!(game.object_view(gear).attached_to, None);
}

const ZOMBIE: Card = Card::from_catalogue_id(5258);
const SIZED_CREATION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTappedSizedToken {
            token: ZOMBIE,
            size: AmountValue::Fixed(6),
        }],
    ),
    ..CardRules::EMPTY
};
const COPY_CREATURE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::CreateCopyTokenFromTargetWithLki],
    ),
    ..CardRules::EMPTY
};

#[test]
fn tapped_sized_creation_copies_the_base_stats_without_the_tapped_status() {
    let creator = Card::from_name("Opt").unwrap();
    let copier = Card::from_name("Unsummon").unwrap();
    let _rules = fixture_rules::activate(&[(creator, &SIZED_CREATION), (copier, &COPY_CREATURE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let create = put(&mut game, player, "Opt", Zone::Hand);
    let copy = put(&mut game, player, "Unsummon", Zone::Hand);
    game.state.players[player.index()].mana = [8; 6];

    cast(&mut game, create, None);
    settle(&mut game);
    let original = game.state.objects.len() as CardId - 1;
    let first = game.object_view(original);
    assert!(first.is_token() && first.tapped);
    assert_eq!((first.power, first.toughness), (6, 6));

    cast(&mut game, copy, Some(Target::Card(original)));
    settle(&mut game);
    let second = game.object_view(game.state.objects.len() as CardId - 1);
    assert_ne!(second.reference.card, original);
    assert!(second.is_token() && !second.tapped);
    assert_eq!((second.power, second.toughness), (6, 6));
    assert!(game.object_view(original).tapped);
}

const EMBLEM: Card = Card::from_catalogue_id(5338);
const CASTING_EMBLEM: CardRules = CardRules {
    effect: Effect::Emblem,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EmblemOpponentsCannotCastNoncreatureSpells],
    }],
    ..CardRules::EMPTY
};

#[test]
fn command_emblem_bars_only_its_opponents_noncreature_casts() {
    let _rules = fixture_rules::activate(&[(EMBLEM, &CASTING_EMBLEM)]);
    let owner = Player::P0;
    let opponent = owner.other();
    let mut game = scenario(opponent);
    let draw = put(&mut game, opponent, "Opt", Zone::Hand);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Hand);
    let land = put(&mut game, opponent, "Island", Zone::Hand);
    game.state.players[opponent.index()].mana = [8; 6];
    game.create_emblem(owner, EMBLEM);

    let forbidden = Action::AnnounceCast { card: draw };
    assert!(!game.legal_actions().contains(&forbidden));
    reject(&mut game, forbidden);
    act(&mut game, Action::PlayLand { card: land });
    cast(&mut game, creature, None);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);

    let mut game = scenario(owner);
    let draw = put(&mut game, owner, "Divination", Zone::Hand);
    game.state.players[owner.index()].mana = [8; 6];
    game.create_emblem(owner, EMBLEM);
    cast(&mut game, draw, None);
    settle(&mut game);
    assert_eq!(game.object_view(draw).zone, Zone::Graveyard);
    assert_eq!(game.exact_hand(owner).len(), 2);
}
