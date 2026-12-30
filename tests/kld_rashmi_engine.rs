//! Public, one-card free cast offers using the triggering spell's frozen mana value.

use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const RASHMI: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            filter: CastFilter::Any,
            relation: CastRelation::You,
            ordinal: Some(1),
        },
        &[Instruction::RevealLibraryTopSpellBelowManaValueElseHand(
            AmountValue::CastSpellManaValue,
        )],
    )],
    ..CardRules::EMPTY
};

const NOOP: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn revealed_cast(game: &Game, card: CardId, face: CastFace) -> Action {
    Action::CastRevealedDuringResolution {
        object: game.object_ref(card),
        face,
    }
}

#[test]
fn first_cast_reveals_one_shared_exact_card_and_offers_only_its_cheaper_spell_face() {
    let source = named("Grizzly Bears");
    let spell = named("Counterspell");
    let _rules = fixture_rules::activate(&[(source, &RASHMI), (spell, &NOOP)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player.other());
        spawn(&mut game, player, source, Zone::Battlefield);
        let hidden_next = put(&mut game, player, "Opt", Zone::Library);
        let top = put(&mut game, player, "Discovery // Dispersal", Zone::Library);
        let first = spawn(&mut game, player, spell, Zone::Hand);
        let second = spawn(&mut game, player, spell, Zone::Hand);
        act(&mut game, Action::Pass);
        cast(&mut game, first, None);
        pass_pair(&mut game);
        // Discovery also costs two, so exact equality sends it straight to hand.
        assert_eq!(game.object_view(top).zone, Zone::Hand);
        assert!(
            game.observe(player.other())
                .known_hand
                .contains(&game.object_ref(top))
        );
        assert_eq!(game.object_view(hidden_next).zone, Zone::Library);
        assert!(game.observe(player.other()).library_cast_look.is_none());
        settle(&mut game);
        if game.actor() == Some(player.other()) {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, second, None);
        settle(&mut game);
        assert_eq!(game.object_view(hidden_next).zone, Zone::Library);
    }

    let player = Player::P0;
    let mut game = scenario(player);
    spawn(&mut game, player, source, Zone::Battlefield);
    let hidden_next = put(&mut game, player, "Opt", Zone::Library);
    let top = put(&mut game, player, "Discovery // Dispersal", Zone::Library);
    let expensive_enabler = put(&mut game, player, "Solemn Simulacrum", Zone::Hand);
    cast(&mut game, expensive_enabler, None);
    pass_pair(&mut game);
    assert_eq!(game.decision_kind(), Some(DecisionKind::ResolutionCasts));
    for viewer in [player, player.other()] {
        let view = game.observe(viewer);
        let looked = view.library_cast_look.unwrap();
        assert!(looked.public);
        assert_eq!(looked.cards.len(), 1);
        assert_eq!(looked.cards[0].reference, game.object_ref(top));
        assert_eq!(
            view.resolution_free_casts.unwrap().remaining,
            [game.object_ref(top)]
        );
    }
    let proposed = revealed_cast(&game, top, CastFace::SplitLeft);
    for invalid in [
        revealed_cast(&game, top, CastFace::SplitRight),
        revealed_cast(&game, hidden_next, CastFace::Normal),
    ] {
        reject(&mut game, invalid);
    }
    let initial = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == proposed)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, proposed);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&initial).unwrap();
    act(&mut indexed, Action::FinishResolutionCasts);
    assert_eq!(indexed.object_view(top).zone, Zone::Hand);
    assert!(
        indexed
            .observe(player.other())
            .known_hand
            .contains(&indexed.object_ref(top))
    );
    assert_eq!(
        indexed.state.players[player.index()].cards_drawn_this_turn,
        0
    );
    pay(&mut game);
    assert!(game.state.resolving.is_none());
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (cast.origin, cast.face, cast.method),
        (Zone::Library, CastFace::SplitLeft, CastMethod::Free)
    );
    assert_eq!(game.object_view(hidden_next).zone, Zone::Library);
}

#[test]
fn zero_land_and_restricted_fallbacks_are_exact_revealed_moves_not_draws() {
    let observer = named("Grizzly Bears");
    let _rules = fixture_rules::activate(&[(observer, &RASHMI)]);
    let player = Player::P1;
    for (spell, top, restricted) in [
        ("Ornithopter", "Ornithopter", false),
        ("Solemn Simulacrum", "Island", false),
        ("Solemn Simulacrum", "Opt", true),
    ] {
        let mut game = scenario(player);
        spawn(&mut game, player, observer, Zone::Battlefield);
        if restricted {
            put(
                &mut game,
                player.other(),
                "Drannith Magistrate",
                Zone::Battlefield,
            );
        }
        let next = put(&mut game, player, "Mountain", Zone::Library);
        let card = put(&mut game, player, top, Zone::Library);
        let cast_card = put(&mut game, player, spell, Zone::Hand);
        cast(&mut game, cast_card, None);
        pass_pair(&mut game);
        assert_eq!(game.decision_kind(), Some(DecisionKind::Priority));
        assert_eq!(game.object_view(card).zone, Zone::Hand);
        assert_eq!(game.top_library_card(player), Some(next));
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
        assert!(!game.state.land_played);
        let public = game.observe(player.other());
        assert!(public.known_hand.contains(&game.object_ref(card)));
        assert!(public.library_cast_look.is_none());
        assert!(public.resolution_free_casts.is_none());
    }
}

#[test]
fn a_countered_x_spell_retains_its_cast_mana_value_for_the_public_offer() {
    let observer = named("Grizzly Bears");
    let _rules = fixture_rules::activate(&[(observer, &RASHMI)]);
    let player = Player::P0;
    let mut game = scenario(player);
    spawn(&mut game, player, observer, Zone::Battlefield);
    let top = put(&mut game, player, "Solemn Simulacrum", Zone::Library);
    let original = put(&mut game, player, "Exsanguinate", Zone::Hand);
    let counter = put(&mut game, player.other(), "Counterspell", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: original });
    act(&mut game, Action::ChooseX { value: 3 });
    pay(&mut game);
    let original_spell = game
        .state
        .stack
        .iter()
        .find(|item| item.source.is_some_and(|source| source.id == original))
        .unwrap();
    assert_eq!(original_spell.mana_value(), 5);
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(original)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(original).zone, Zone::Graveyard);
    pass_pair(&mut game);
    assert_eq!(game.decision_kind(), Some(DecisionKind::ResolutionCasts));
    assert!(
        game.legal_actions()
            .contains(&revealed_cast(&game, top, CastFace::Normal))
    );
    act(&mut game, Action::FinishResolutionCasts);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
}

const CAST_VALUE_FLOOR: CardRules = CardRules {
    effect: Effect::Creature(9, 10),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSpellMinimumManaValue(4)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn spell_value_floor_checks_creatures_and_noncreatures_and_bounds_paid_x() {
    let actor = Player::P0;
    let other = actor.other();
    let look = named("Hill Giant");
    let _rules = fixture_rules::activate(&[(look, &CAST_VALUE_FLOOR)]);
    let mut game = scenario(actor);
    let restriction = spawn(&mut game, other, look, Zone::Battlefield);
    let cheap_spell = put(&mut game, actor, "Opt", Zone::Hand);
    let cheap_creature = put(&mut game, actor, "Grizzly Bears", Zone::Hand);
    let allowed_creature = put(&mut game, actor, "Solemn Simulacrum", Zone::Hand);
    let variable = put(&mut game, actor, "Exsanguinate", Zone::Hand);
    let disguise = put(&mut game, actor, "Vengeful Creeper", Zone::Hand);
    let offers = |game: &Game, card| {
        game.legal_actions().iter().any(|action| matches!(action,
            Action::AnnounceCast { card: candidate } | Action::Cast { card: candidate, .. } if *candidate == card
        ))
    };
    for card in [cheap_spell, cheap_creature] {
        reject(&mut game, Action::AnnounceCast { card });
        assert!(!offers(&game, card));
    }
    assert!(offers(&game, allowed_creature));
    assert!(offers(&game, disguise));
    reject(&mut game, Action::AnnounceDisguise { card: disguise });
    let mut restricted = game.clone();
    restricted.state.players[actor.index()].mana = [0, 0, 2, 0, 0, 1];
    reject(&mut restricted, Action::AnnounceCast { card: variable });

    let mut departed = game.clone();
    departed.move_object(restriction, Zone::Graveyard);
    assert!(offers(&departed, cheap_spell));
    assert!(offers(&departed, cheap_creature));

    game.state.players[actor.index()].mana = [0, 0, 2, 0, 0, 4];
    act(&mut game, Action::AnnounceCast { card: variable });
    let domain = game.x_choice().unwrap();
    assert_eq!(
        domain.intervals,
        [XInterval {
            minimum: 2,
            maximum: 4
        }]
    );
    reject(&mut game, Action::ChooseX { value: 1 });
    reject(&mut game, Action::ChooseX { value: 5 });
    let choice = Action::ChooseX { value: 2 };
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choice)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();
    act(&mut game, choice);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.snapshot(), checkpoint);
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 4);
    settle(&mut game);
    assert_eq!(game.state.players[other.index()].life, 18);
    assert_eq!(game.state.players[actor.index()].life, 22);
}

#[test]
fn spell_value_floor_rejects_an_x_zero_top_card_during_free_resolution_casting() {
    let actor = Player::P0;
    let cast_floor = named("Hill Giant");
    let rashmi = named("Grizzly Bears");
    let _rules = fixture_rules::activate(&[(cast_floor, &CAST_VALUE_FLOOR), (rashmi, &RASHMI)]);
    let mut game = scenario(actor);
    spawn(&mut game, actor.other(), cast_floor, Zone::Battlefield);
    spawn(&mut game, actor, rashmi, Zone::Battlefield);
    let card = put(&mut game, actor, "Exsanguinate", Zone::Library);
    let trigger = put(&mut game, actor, "Solemn Simulacrum", Zone::Hand);
    cast(&mut game, trigger, None);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.object_view(card).zone, Zone::Hand);
    assert!(
        game.observe(actor.other())
            .known_hand
            .contains(&game.object_ref(card))
    );
}

#[test]
fn spell_value_floor_reads_its_provider_cohort_once_for_the_action_menu() {
    let actor = Player::P0;
    let cast_floor = named("Hill Giant");
    let _rules = fixture_rules::activate(&[(cast_floor, &CAST_VALUE_FLOOR)]);
    let measure = |proposals, providers| {
        let mut game = scenario(actor);
        for _ in 0..providers {
            spawn(&mut game, actor.other(), cast_floor, Zone::Battlefield);
        }
        let cheap = (0..proposals)
            .map(|_| put(&mut game, actor, "Opt", Zone::Hand))
            .collect::<Vec<_>>();
        Game::take_relation_reads();
        let actions = game.legal_actions();
        let reads = Game::take_relation_reads();
        assert!(actions.iter().all(|action| match action {
            Action::AnnounceCast { card } | Action::Cast { card, .. } => !cheap.contains(card),
            _ => true,
        }));
        assert!(
            reads < 8 * (proposals + providers) + 64,
            "{proposals} spells and {providers} static sources read {reads} rows"
        );
        reads
    };
    let narrow = measure(12, 12);
    let wider_hand = measure(48, 12);
    let wider_board = measure(12, 48);
    let wide = measure(48, 48);
    eprintln!("spell value floor relation reads: {narrow}, {wider_hand}, {wider_board}, {wide}");
    assert!(wide <= wider_hand + wider_board + 48);
}
