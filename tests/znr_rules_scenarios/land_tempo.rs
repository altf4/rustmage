//! Counted land sacrifices, turn-duration replacement order, and attached land mana.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const CONTROLLED_LANDS: SacrificeFilter = SacrificeFilter {
    kinds: 2,
    keywords: Keywords::NONE,
    other: false,
    source_only: false,
    nonland: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};
const LITHOFORM: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SacrificeAndCount {
                filter: CONTROLLED_LANDS,
                amount: AmountValue::ChosenX,
            },
            Instruction::DrawScaled(PlayerSet::Controller, AmountValue::MovedCount),
            Instruction::AdditionalLandPlaysScaled(AmountValue::ChosenX),
            Instruction::ControlledLandsEnterTappedUntilCleanup,
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const PREVENT_SACRIFICE_MOVE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PreventControlledPermanentGraveyardMove],
    }],
    ..CardRules::EMPTY
};
const ZERO_BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];
const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const COLORLESS_TAP: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed(COLORLESS))],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};
const BLIGHT: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 2,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    })),
    aura: Some(AuraSpec {
        kinds: 2,
        relation: -1,
        bonus: ZERO_BONUS,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    activated: &[
        COLORLESS_TAP,
        ActivatedAbility {
            cost: ActivationCost {
                life: 1,
                ..COLORLESS_TAP.cost
            },
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..COLORLESS_TAP
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::ClearAttachedLandSubtypes,
            StaticAbilityFragment::RemoveAttachedAbilities,
            StaticAbilityFragment::AttachmentManaActivation(0),
            StaticAbilityFragment::AttachmentManaActivation(1),
        ],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn cast_x(game: &mut Game, card: CardId, value: u32) -> ObjectRef {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseX { value });
    pay(game);
    let exact_spell = game.object_ref(card);
    assert_eq!(game.object_view(card).zone, Zone::Stack);
    act(game, Action::Pass);
    act(game, Action::Pass);
    exact_spell
}

fn mana_route(game: &Game, aura: CardId, land: CardId, ability: u16, production: Mana) -> Action {
    Action::AnnounceGrantedManaTemplate {
        source: game.object_ref(land),
        grantor: game.object_ref(aura),
        ability,
        production,
    }
}

fn resolve_mana_route(game: &mut Game, action: Action, production: Mana) {
    act(game, action);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    if matches!(game.state.pending, Pending::EffectMana { .. }) {
        act(game, Action::ChooseMana { production });
    }
}

#[test]
fn x_counts_land_permission_separately_from_the_actual_sacrifice_batch() {
    let spell = named("Light Up the Night");
    let ward = named("Short Bow");
    let _rules = fixture_rules::activate(&[(spell, &LITHOFORM), (ward, &PREVENT_SACRIFICE_MOVE)]);
    for destination in [Zone::Graveyard, Zone::Battlefield, Zone::Exile] {
        let p = Player::P0;
        let mut game = scenario(p);
        match destination {
            Zone::Battlefield => {
                spawn(&mut game, p, ward, Zone::Battlefield);
            }
            Zone::Exile => {
                put(&mut game, p.other(), "Rest in Peace", Zone::Battlefield);
            }
            _ => {}
        }
        let first = spawn(&mut game, p, Card::Forest, Zone::Battlefield);
        let second = put(&mut game, p, "Island", Zone::Battlefield);
        let creature = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let foreign = spawn(&mut game, p.other(), Card::Forest, Zone::Battlefield);
        let spell = spawn(&mut game, p, spell, Zone::Hand);
        let hand: Vec<_> = (0..6)
            .map(|_| spawn(&mut game, p, Card::Forest, Zone::Hand))
            .collect();

        cast_x(&mut game, spell, 3);
        assert!(game.on_battlefield(first) && game.on_battlefield(second));
        let choice = game.observe(p).effect_choice.unwrap();
        assert_eq!(choice.required[p.index()], 2);
        assert!(!choice.candidates.contains(&game.object_ref(foreign)));
        assert!(!choice.candidates.contains(&game.object_ref(creature)));
        assert!(!game.legal_actions().contains(&Action::FinishEffectChoice));
        let action = Action::Sacrifice {
            object: game.object_ref(first),
        };
        let checkpoint = game.snapshot();
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut game, action.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert!(game.on_battlefield(first));
        let object = game.object_ref(second);
        act(&mut game, Action::Sacrifice { object });
        settle(&mut game);

        let player = &game.state.players[p.index()];
        assert_eq!(
            player.cards_drawn_this_turn,
            if destination == Zone::Battlefield {
                0
            } else {
                2
            }
        );
        assert_eq!(player.extra_land_plays_remaining, 3);
        for old in [first, second] {
            assert_eq!(game.object_view(old).zone, destination);
        }
        assert!(game.on_battlefield(creature) && game.on_battlefield(foreign));
        for card in hand.iter().take(4).copied() {
            act(&mut game, Action::PlayLand { card });
            assert!(game.object_view(card).tapped && game.on_battlefield(card));
        }
        assert_eq!(game.state.players[p.index()].extra_land_plays_remaining, 0);
        reject(&mut game, Action::PlayLand { card: hand[4] });
    }
}

#[test]
fn zero_x_still_applies_to_controlled_entries_until_cleanup_and_matches_the_funding_world() {
    let spell = named("Light Up the Night");
    let _rules = fixture_rules::activate(&[(spell, &LITHOFORM)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let existing = spawn(&mut game, p, Card::Forest, Zone::Battlefield);
    let spell = spawn(&mut game, p, spell, Zone::Hand);
    cast_x(&mut game, spell, 0);
    assert!(game.on_battlefield(existing) && !game.object_view(existing).tapped);
    assert_eq!(game.state.players[p.index()].extra_land_plays_remaining, 0);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 0);

    let own = spawn(&mut game, p, Card::Forest, Zone::Hand);
    let foreign = spawn(&mut game, p, Card::Forest, Zone::Exile);
    let mut opponent_move = game.entry_move(foreign, Zone::Battlefield, false);
    opponent_move.controller = p.other();
    let moves = vec![
        game.entry_move(own, Zone::Battlefield, false),
        opponent_move,
    ];
    let goal = FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let funding = FundingState::from_game(&game, &goal);
    let mut projected = None;
    funding.after_entries(moves.clone(), &[], &mut |world| {
        let query = characteristic_query::CharacteristicQuery::in_world(world);
        projected = Some([own, foreign].map(|id| query.object_view(id).tapped));
        true
    });
    game.stage_entries(moves, None);
    game.advance_entries();
    assert_eq!(projected, Some([true, false]));
    assert_eq!(
        [own, foreign].map(|id| game.object_view(id).tapped),
        [true, false]
    );

    game.state.step = Step::End;
    game.state.priority = p;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.active, p.other());
    let new_land = spawn(&mut game, p, Card::Forest, Zone::Hand);
    game.move_object(new_land, Zone::Battlefield);
    assert!(game.on_battlefield(new_land) && !game.object_view(new_land).tapped);
}

#[test]
fn modal_entry_orders_life_and_the_tapped_and_untapped_replacements_independently() {
    let spell = named("Light Up the Night");
    let back = named("Watery Grave");
    let front = named("Negate");
    let rules = fixture_rules::activate(&[(spell, &LITHOFORM)]);
    rules.pair_faces(front, back);
    let p = Player::P0;
    let mut game = scenario(p);
    let untapped = put(&mut game, p, "Spelunking", Zone::Battlefield);
    let spell = spawn(&mut game, p, spell, Zone::Hand);
    let replacement = cast_x(&mut game, spell, 0);
    let modal = spawn(&mut game, p, front, Zone::Hand);
    let original = game.object_ref(modal);
    let untapped = game.object_ref(untapped);
    act(&mut game, Action::PlayLandBack { card: modal });
    let entry = game.observe(p.other()).entry_replacement.unwrap();
    assert_eq!((entry.object, entry.card), (original, back));
    assert_eq!(entry.effects.len(), 3);

    act(
        &mut game,
        Action::ChooseEntryReplacement {
            source: original,
            intrinsic: true,
        },
    );
    assert_eq!(game.observe(p.other()).entry_life.unwrap().cost, 2);
    act(&mut game, Action::ChooseEntryLife { pay: true });
    let mut tapped_last = game.clone();
    act(
        &mut tapped_last,
        Action::ChooseEntryReplacement {
            source: untapped,
            intrinsic: false,
        },
    );
    assert!(tapped_last.object_view(modal).tapped);
    act(
        &mut game,
        Action::ChooseEntryReplacement {
            source: replacement,
            intrinsic: false,
        },
    );
    assert!(!game.object_view(modal).tapped);
    for result in [&game, &tapped_last] {
        assert!(result.on_battlefield(modal));
        assert_eq!(result.object_view(modal).card, back);
        assert_eq!(result.observe(p).players[p.index()].life, STARTING_LIFE - 2);
        assert_eq!(
            result.observe(p).players[p.index()].lands_entered_this_turn,
            1
        );
    }
}

#[test]
fn the_aura_strips_old_land_types_and_gives_both_mana_abilities_to_the_land_controller() {
    let aura = named("Find the Path");
    let _rules = fixture_rules::activate(&[(aura, &BLIGHT)]);
    let p = Player::P1;
    let controller = p.other();
    let mut game = scenario(p);
    let basic = put(&mut game, controller, "Island", Zone::Battlefield);
    let artifact = put(
        &mut game,
        controller,
        "Scene of the Crime",
        Zone::Battlefield,
    );
    let earlier = put(&mut game, p, "Nature's Embrace", Zone::Hand);
    cast(&mut game, earlier, Some(Target::Card(basic)));
    settle(&mut game);
    let earlier_grant = Action::TapGrantedMana {
        card: basic,
        grantor: game.object_ref(earlier),
        production: [0, 2, 0, 0, 0, 0],
    };
    game.state.priority = controller;
    assert!(game.legal_actions().contains(&earlier_grant));
    game.state.priority = p;
    let a = spawn(&mut game, p, aura, Zone::Hand);
    cast(&mut game, a, Some(Target::Card(basic)));
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(
        game.object_view(a).attached_to,
        Some(game.object_ref(basic))
    );
    assert_eq!(game.object_view(basic).kinds & 2, 2);
    assert!(game.object_view(basic).card.is_basic_land());
    assert!(!game.object_view(basic).has_subtype("Island"));
    let free = mana_route(&game, a, basic, 0, COLORLESS);
    let blue = mana_route(&game, a, basic, 1, BLUE);
    reject(&mut game, free.clone());
    reject(&mut game, blue.clone());

    let mut later_effect = game.clone();
    let later = put(&mut later_effect, p, "Nature's Embrace", Zone::Hand);
    cast(&mut later_effect, later, Some(Target::Card(basic)));
    settle(&mut later_effect);
    later_effect.state.priority = controller;
    reject(&mut later_effect, earlier_grant.clone());
    assert!(
        later_effect
            .legal_actions()
            .contains(&Action::TapGrantedMana {
                card: basic,
                grantor: later_effect.object_ref(later),
                production: [0, 2, 0, 0, 0, 0],
            })
    );

    game.state.priority = controller;
    game.state.players[controller.index()].mana = [0; 6];
    reject(&mut game, earlier_grant);
    reject(&mut game, Action::TapMana { card: basic });
    let mut no_life = game.clone();
    no_life.state.players[controller.index()].life = 0;
    reject(&mut no_life, blue.clone());
    assert!(no_life.legal_actions().contains(&free));

    let mut colorless = game.clone();
    resolve_mana_route(&mut colorless, free, COLORLESS);
    assert_eq!(colorless.state.players[controller.index()].mana, COLORLESS);
    assert_eq!(
        colorless.observe(controller).players[controller.index()].life,
        STARTING_LIFE
    );
    assert!(colorless.object_view(basic).tapped && colorless.state.stack.is_empty());

    let opt = put(&mut game, controller, "Opt", Zone::Hand);
    let mut short = game.clone();
    short.state.players[controller.index()].life = 0;
    reject(&mut short, Action::AnnounceCast { card: opt });
    act(&mut game, Action::AnnounceCast { card: opt });
    resolve_mana_route(&mut game, blue, BLUE);
    assert_eq!(game.state.players[controller.index()].mana, BLUE);
    assert_eq!(
        game.observe(controller).players[controller.index()].life,
        STARTING_LIFE - 1
    );
    pay(&mut game);
    assert_eq!(game.object_view(opt).zone, Zone::Stack);
    assert_eq!(game.state.players[controller.index()].mana, [0; 6]);

    game.move_object(a, Zone::Graveyard);
    assert!(game.object_view(basic).has_subtype("Island"));
    assert_eq!(game.object_view(artifact).kinds & (2 | 16), 2 | 16);
}

#[test]
fn an_illegal_aura_target_skips_the_draw_and_a_legal_nonbasic_keeps_nonland_types() {
    let aura = named("Find the Path");
    let _rules = fixture_rules::activate(&[(aura, &BLIGHT)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let cave = put(&mut game, p.other(), "Hidden Courtyard", Zone::Battlefield);
    let land_artifact = put(
        &mut game,
        p.other(),
        "Scene of the Crime",
        Zone::Battlefield,
    );
    let first = spawn(&mut game, p, aura, Zone::Hand);
    cast(&mut game, first, Some(Target::Card(cave)));
    let mut removed = game.clone();
    removed.move_object(cave, Zone::Exile);
    settle(&mut removed);
    assert_eq!(removed.state.players[p.index()].cards_drawn_this_turn, 0);
    assert_eq!(removed.object_view(first).zone, Zone::Graveyard);
    settle(&mut game);
    assert!(!game.object_view(cave).has_subtype("Cave"));
    assert!(!game.object_view(cave).card.is_basic_land());
    let second = spawn(&mut game, p, aura, Zone::Hand);
    cast(&mut game, second, Some(Target::Card(land_artifact)));
    settle(&mut game);
    let enchanted = game.object_view(land_artifact);
    assert_eq!(enchanted.kinds & (2 | 16), 2 | 16);
    assert!(enchanted.has_subtype("Clue"));
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
}
