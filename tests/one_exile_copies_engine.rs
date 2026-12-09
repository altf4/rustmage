//! Exile and copy instructions keep exact objects and copiable battlefield facts.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::engine::characteristic_layers::AnimationTypeMode;
use rustmage_core::{cards::*, engine::*};

const KAYA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            loyalty: Some(-3),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1 | 32,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::ExileTargetRememberSpiritCopy,
            Instruction::CreateRememberedCopies,
        ],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const RETURNING_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureType),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const KINZU: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDies {
            relation: CastRelation::You,
            other: true,
            nontoken: true,
            subtype: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::MayPayLifeExileDeathAndCopy {
            life: 2,
            exceptions: &CopyExceptions {
                base: Some((1, 1)),
                add_toxic: 1,
                ..CopyExceptions::NONE
            },
        }],
    }],
    ..CardRules::EMPTY
};
const CLONE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const TOXIC_DONOR: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        toxic: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const NO_EXILE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeExiled],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn kaya_card() -> Card {
    named("Ajani, Caller of the Pride")
}

fn walker(game: &mut Game, player: Player) -> CardId {
    let source = spawn(game, player, kaya_card(), Zone::Battlefield);
    game.add_counter(source, CounterKind::Loyalty, 6);
    source
}

fn activate_exile(game: &mut Game, source: CardId, target: CardId) {
    let counters = Counters::default();
    let target = Target::Card(target);
    let direct = Action::Activate {
        card: source,
        ability: 0,
        target: Some(target),
        payment: [0; 6],
        counter_payment: counters.clone(),
    };
    if game.legal_actions().contains(&direct) {
        act(game, direct);
    } else {
        act(
            game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: counters,
            },
        );
        act(game, Action::ChooseTarget { target });
        pay(game);
    }
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 3);
}

fn exile(game: &mut Game, source: CardId, target: CardId) {
    activate_exile(game, source, target);
    settle(game);
}

fn tokens(game: &Game, player: Player) -> Vec<ObjectView> {
    game.observe(player)
        .objects
        .into_iter()
        .filter(|object| object.zone == Zone::Battlefield && object.token.is_some())
        .collect()
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn kaya_spirit_is_additive_except_that_color_and_base_are_replaced_in_copiable_values() {
    let _rules = fixture_rules::activate(&[(kaya_card(), &KAYA)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = walker(&mut game, player);
    let enchantment = put(&mut game, opponent, "Phyrexian Arena", Zone::Battlefield);
    let mut enchant = game.clone();
    exile(&mut enchant, source, enchantment);
    let spirit = tokens(&enchant, player).pop().unwrap();
    assert_eq!(spirit.kinds & (1 | 32), 1 | 32);
    assert!(enchant.has_subtype(spirit.id, "Spirit"));
    assert_eq!(enchant.object_view(enchantment).zone, Zone::Exile);

    let original = CopyRecipe::new(named("Grizzly Bears")).with_exceptions(CopyExceptions {
        add_colors: 8,
        add_card_types: 16,
        add_keywords: Keywords::TRAMPLE,
        ..CopyExceptions::NONE
    });
    game.stage_copy_creation(opponent, original, 1);
    assert!(!game.advance_entries());
    let bear = tokens(&game, player).pop().unwrap();
    assert_eq!(bear.colors, 24);
    game.add_counter(bear.id, CounterKind::PlusOne, 2);
    game.grant_keyword_effects(&[bear.id], bear.reference, Keywords::HASTE);
    exile(&mut game, source, bear.id);
    let copied = tokens(&game, player).pop().unwrap();
    assert_eq!(copied.controller, player);
    assert_eq!(copied.kinds & 17, 17);
    assert_eq!(copied.colors, 1);
    assert_eq!((copied.power, copied.toughness), (1, 1));
    assert_eq!(game.counter_count(copied.id, CounterKind::PlusOne), 0);
    assert!(game.has_subtype(copied.id, "Bear"));
    assert!(game.has_subtype(copied.id, "Spirit"));
    assert!(
        copied
            .keywords
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    assert!(!copied.keywords.contains(Keywords::HASTE));
    let recipe = game.copiable_recipe(copied.reference);
    game.stage_copy_creation(opponent, recipe, 1);
    assert!(!game.advance_entries());
    let second = tokens(&game, player)
        .into_iter()
        .find(|object| object.controller == opponent)
        .unwrap();
    assert_eq!(second.colors, 1);
    assert!(second.keywords.contains(Keywords::FLYING));
    assert!(game.has_subtype(second.id, "Spirit"));
}

#[test]
fn kaya_resumes_the_exact_spirit_copy_after_a_linked_return_entry_choice() {
    let _rules = fixture_rules::activate(&[
        (kaya_card(), &KAYA),
        (Card::GrizzlyBears, &RETURNING_CREATURE),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = walker(&mut game, player);
    let enchantment = put(&mut game, opponent, "Banishing Light", Zone::Battlefield);
    let returning = put(&mut game, opponent, "Grizzly Bears", Zone::Exile);
    game.state.exile_links.push(ExileLink {
        source: game.object_ref(enchantment),
        exiled: game.object_ref(returning),
        return_zone: Zone::Battlefield,
        ability_origin: None,
    });

    activate_exile(&mut game, source, enchantment);
    passes(&mut game);
    assert_eq!(game.actor(), Some(opponent));
    assert_eq!(game.object_view(enchantment).zone, Zone::Exile);
    assert!(tokens(&game, player).is_empty());
    let choice = Action::ChooseEntryValue {
        value: EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap()),
    };
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &choice)
        .unwrap();
    let mut restored = scenario(player);
    restored.restore(&checkpoint).unwrap();
    restored
        .apply_index(opponent, restored.revision(), index)
        .unwrap();
    act(&mut game, choice);
    assert_eq!(game.snapshot(), restored.snapshot());
    assert!(game.on_battlefield(returning));
    let created = tokens(&game, player);
    assert_eq!(created.len(), 1);
    let spirit = &created[0];
    assert_eq!(spirit.card, named("Banishing Light"));
    assert_eq!(spirit.controller, player);
    assert_eq!((spirit.kinds, spirit.colors), (1 | 32, 1));
    assert_eq!((spirit.power, spirit.toughness), (1, 1));
    assert!(spirit.keywords.contains(Keywords::FLYING));
    assert!(game.has_subtype(spirit.id, "Spirit"));
}

#[test]
fn kaya_exiles_live_and_masked_copiable_auras_without_creating_a_token() {
    let _rules = fixture_rules::activate(&[(kaya_card(), &KAYA)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = walker(&mut game, player);
    let creature = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let aura = put(&mut game, player, "Pacifism", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    let mut live_aura = game.clone();
    exile(&mut live_aura, source, aura);
    assert_eq!(live_aura.object_view(aura).zone, Zone::Exile);
    assert!(tokens(&live_aura, player).is_empty());

    game.change_object_form(
        game.object_ref(aura),
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((3, 3)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::Permanent,
        },
        AnimationTypeMode::ReplaceWithCreature,
    );
    assert_eq!(game.object_view(aura).kinds & (1 | 32), 1);
    exile(&mut game, source, aura);
    assert_eq!(game.object_view(aura).zone, Zone::Exile);
    assert!(tokens(&game, player).is_empty());
}

#[test]
fn kinzu_pays_for_the_exact_death_card_and_copies_the_old_battlefield_recipe() {
    let kinzu = named("Goblin Piker");
    let bear = named("Bear Cub");
    let donor = named("Hill Giant");
    let lock = named("Candy Trail");
    let _rules = fixture_rules::activate(&[
        (kinzu, &KINZU),
        (bear, &CLONE),
        (donor, &TOXIC_DONOR),
        (lock, &NO_EXILE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, kinzu, Zone::Battlefield);
    let original = spawn(&mut game, player, donor, Zone::Battlefield);
    let clone = spawn(&mut game, player, bear, Zone::Hand);
    cast(&mut game, clone, None);
    passes(&mut game);
    let object = game.object_ref(original);
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(object),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(clone).card, donor);
    game.add_counter(clone, CounterKind::PlusOne, 1);
    game.grant_keyword_effects(&[clone], game.object_ref(clone), Keywords::FLYING);
    game.move_object(clone, Zone::Graveyard);
    game.prepare_triggers();
    let receipt = game.object_ref(clone);
    assert_eq!(game.object_view(clone).card, bear);
    assert!(game.state.stack.last().unwrap().targets.is_empty());

    let mut stale = game.clone();
    stale.move_object(clone, Zone::Exile);
    stale.move_object(clone, Zone::Graveyard);
    assert_ne!(stale.object_ref(clone), receipt);
    settle(&mut stale);
    assert!(tokens(&stale, player).is_empty());
    assert_eq!(stale.state.players[player.index()].life, 20);

    let mut prohibited = game.clone();
    spawn(&mut prohibited, player.other(), lock, Zone::Battlefield);
    settle(&mut prohibited);
    assert!(tokens(&prohibited, player).is_empty());
    assert_eq!(prohibited.state.players[player.index()].life, 20);

    let mut poor = game.clone();
    poor.state.players[player.index()].life = 1;
    settle(&mut poor);
    assert_eq!(poor.object_ref(clone), receipt);

    game.move_object(source, Zone::Graveyard);
    passes(&mut game);
    let checkpoint = game.snapshot();
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionLife);
    assert_eq!(declined.object_ref(clone), receipt);
    assert_eq!(declined.state.players[player.index()].life, 20);
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::PayResolutionLife)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, Action::PayResolutionLife);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.snapshot(), checkpoint);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 18);
    assert_eq!(game.object_view(clone).zone, Zone::Exile);
    let token = tokens(&game, player).pop().unwrap();
    assert_eq!(token.card, donor);
    assert_eq!((token.power, token.toughness), (1, 1));
    assert_eq!(token.toxic, 3);
    assert!(token.keywords.contains(Keywords::TRAMPLE));
    assert!(!token.keywords.contains(Keywords::FLYING));
    assert_eq!(game.counter_count(token.id, CounterKind::PlusOne), 0);
}
