//! Acceptance scenarios for Dominaria United's shared physical card definitions.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn indexed_twin(game: &mut Game, action: Action) {
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut twin = game.clone();
    twin.apply_index(actor, twin.revision(), index).unwrap();
    act(game, action);
    assert_eq!(game.snapshot(), twin.snapshot());
}

#[test]
fn prayer_of_binding_flashes_and_gains_life_with_no_target_or_a_live_target() {
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(opponent);
        let enemy = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
        let friendly = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let prayer = put(&mut game, player, "Prayer of Binding", Zone::Hand);
        act(&mut game, Action::Pass);
        cast(&mut game, prayer, None);
        pass_pair(&mut game);
        reject(&mut game, target(land));
        reject(&mut game, target(friendly));
        let before = game.snapshot();

        let mut no_target = game.clone();
        indexed_twin(&mut no_target, Action::FinishTargets);
        settle(&mut no_target);
        assert_eq!(no_target.state.players[player.index()].life, 22);
        assert!(no_target.on_battlefield(enemy));

        act(&mut game, target(enemy));
        finish_targets(&mut game);
        let mut departed = game.clone();
        departed.move_object(prayer, Zone::Graveyard);
        settle(&mut departed);
        assert_eq!(departed.state.players[player.index()].life, 22);
        assert!(departed.on_battlefield(enemy));

        let mut illegal = game.clone();
        illegal.move_object(enemy, Zone::Graveyard);
        settle(&mut illegal);
        assert_eq!(illegal.state.players[player.index()].life, 20);

        let prior = game.object_ref(enemy);
        settle(&mut game);
        assert_eq!(game.object_view(enemy).zone, Zone::Exile);
        assert_eq!(game.state.players[player.index()].life, 22);
        game.move_object(prayer, Zone::Graveyard);
        settle(&mut game);
        assert!(game.on_battlefield(enemy));
        assert_ne!(game.object_ref(enemy), prior);
        assert_eq!(game.object_view(enemy).controller, opponent);
        game.restore(&before).unwrap();
        assert_eq!(game.state.players[player.index()].life, 20);
    }
}

#[test]
fn micromancer_searches_privately_and_reveals_only_the_selected_one_mana_spell() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Micromancer", Zone::Hand);
    let instant = put(&mut game, player, "Opt", Zone::Library);
    let sorcery = put(&mut game, player, "Sleight of Hand", Zone::Library);
    let permanent = put(&mut game, player, "Healer's Hawk", Zone::Library);
    let expensive = put(&mut game, player, "Negate", Zone::Library);
    let zero = put(&mut game, player, "Forest", Zone::Library);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(
        decline.state.players[player.index()].library,
        game.state.players[player.index()].library
    );
    indexed_twin(&mut game, Action::ChooseOptional { accept: true });
    for id in [permanent, expensive, zero] {
        reject(&mut game, Action::ChooseSearch { card: id });
    }
    assert!(
        game.legal_actions()
            .contains(&Action::ChooseSearch { card: sorcery })
    );
    for id in [instant, sorcery, permanent, expensive] {
        assert!(!game.observe(opponent).objects.iter().any(|o| o.id == id));
    }

    let mut unchosen = game.clone();
    act(&mut unchosen, Action::FinishSearch);
    assert_ne!(unchosen.state.rng, decline.state.rng);
    assert_eq!(unchosen.hand_count(player), 0);

    indexed_twin(&mut game, Action::ChooseSearch { card: instant });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(instant).zone, Zone::Hand);
    let public = game.observe(opponent);
    assert!(public.known_hand.contains(&game.object_ref(instant)));
    assert!(!public.objects.iter().any(|o| o.id == sorcery));
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
}

#[test]
fn pilfer_reveals_the_whole_hand_but_only_allows_discarding_a_nonland() {
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let pilfer = put(&mut game, player, "Pilfer", Zone::Hand);
        let land = put(&mut game, opponent, "Forest", Zone::Hand);
        let instant = put(&mut game, opponent, "Shock", Zone::Hand);
        let creature = put(&mut game, opponent, "Hill Giant", Zone::Hand);
        let mut lands = game.clone();
        lands.move_object(instant, Zone::Library);
        lands.move_object(creature, Zone::Library);
        cast(&mut lands, pilfer, Some(Target::Player(opponent)));
        settle(&mut lands);
        assert!(
            lands
                .observe(player)
                .known_hand
                .contains(&lands.object_ref(land))
        );

        cast(&mut game, pilfer, Some(Target::Player(opponent)));
        pass_pair(&mut game);
        let visible = game.observe(player);
        for card in [land, instant, creature] {
            assert!(visible.known_hand.contains(&game.object_ref(card)));
        }
        let land = game.object_ref(land);
        reject(&mut game, Action::ChooseRevealedDiscard { object: land });
        let object = game.object_ref(instant);
        indexed_twin(&mut game, Action::ChooseRevealedDiscard { object });
        settle(&mut game);
        assert_eq!(game.object_view(instant).zone, Zone::Graveyard);
        assert_eq!(game.object_view(creature).zone, Zone::Hand);
    }
}

#[test]
fn balmor_buffs_the_resolution_cohort_even_when_its_spell_is_countered() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let balmor = put(
        &mut game,
        player,
        "Balmor, Battlemage Captain",
        Zone::Battlefield,
    );
    let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let negate = put(&mut game, opponent, "Negate", Zone::Hand);
    assert!(game.keywords(balmor).contains(Keywords::FLYING));
    cast(&mut game, shock, Some(Target::Player(opponent)));
    assert_eq!(game.state.stack.len(), 2);
    let mut copied = game.clone();
    let template = copied.state.stack[0].clone();
    let copy = copied.allocate_spell_copy(&template, player);
    copied.state.stack.push(copy);
    settle(&mut copied);
    assert_eq!(copied.state.players[opponent.index()].life, 16);
    assert_eq!(stats(&copied, ally), (3, 2));

    act(&mut game, Action::Pass);
    cast(&mut game, negate, Some(Target::Spell(shock)));
    assert_eq!(game.state.stack.len(), 3);
    settle(&mut game);
    assert_eq!(game.object_view(shock).zone, Zone::Graveyard);
    assert_eq!(stats(&game, balmor), (2, 3));
    assert_eq!(stats(&game, ally), (3, 2));
    assert_eq!(stats(&game, enemy), (2, 2));
    assert!(game.keywords(ally).contains(Keywords::TRAMPLE));
    assert!(!game.keywords(enemy).contains(Keywords::TRAMPLE));

    let late = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, late, None);
    settle(&mut game);
    assert_eq!(stats(&game, late), (2, 2));
    assert!(!game.keywords(late).contains(Keywords::TRAMPLE));
    let sorcery = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, sorcery, None);
    // Trample is already active. Resolving the next team boost must not
    // rebuild the ability layer once per candidate, including library cards.
    let resolve_boost = |mut branch: Game| {
        let before = ability_evaluation::EVALUATION_COUNT.with(std::cell::Cell::get);
        branch.resolve_top();
        let count = ability_evaluation::EVALUATION_COUNT.with(std::cell::Cell::get) - before;
        assert_eq!(stats(&branch, late), (3, 2));
        assert!(branch.keywords(late).contains(Keywords::TRAMPLE));
        count
    };
    let mut larger = game.clone();
    for _ in 0..16 {
        put(&mut larger, player, "Grizzly Bears", Zone::Battlefield);
        put(&mut larger, opponent, "Forest", Zone::Library);
    }
    assert_eq!(resolve_boost(game.clone()), resolve_boost(larger));
    settle(&mut game);
    assert_eq!(stats(&game, late), (3, 2));
    assert_eq!(stats(&game, ally), (4, 2));
    game.finish_cleanup();
    assert_eq!(stats(&game, ally), (2, 2));
    assert!(!game.keywords(ally).contains(Keywords::TRAMPLE));
}

fn attacks(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn garna_uses_the_attack_state_at_each_simultaneous_death() {
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let garna = put(
            &mut game,
            player,
            "Garna, Bloodfist of Keld",
            Zone::Battlefield,
        );
        let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let bystander = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let enemy = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        attacks(&mut game, &[attacker]);
        game.sacrifice_batch(&[
            (player, garna),
            (player, attacker),
            (player, bystander),
            (opponent, enemy),
        ]);
        game.give_priority();
        game.prepare_triggers();
        assert_eq!(game.state.ordering_triggers.len(), 2);
        while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
        }
        settle(&mut game);
        assert_eq!(game.hand_count(player), 1);
        assert_eq!(game.state.players[opponent.index()].life, 19);
        assert!(
            [garna, attacker, bystander, enemy]
                .into_iter()
                .all(|id| game.object_view(id).zone == Zone::Graveyard)
        );
    }
}

#[test]
fn magnigoth_sentry_blocks_flying_with_reach() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let sentry = put(&mut game, player, "Magnigoth Sentry", Zone::Battlefield);
    let grounded = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let attacker = put(&mut game, opponent, "Healer's Hawk", Zone::Battlefield);
    assert_eq!(stats(&game, sentry), (4, 4));
    assert!(game.keywords(sentry).contains(Keywords::REACH));
    assert!(!game.keywords(sentry).contains(Keywords::FLYING));
    attacks(&mut game, &[attacker]);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: grounded,
            attacker,
        },
    );
    indexed_twin(
        &mut game,
        Action::Block {
            blocker: sentry,
            attacker,
        },
    );
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.object_view(attacker).zone, Zone::Graveyard);
    assert_eq!(game.object_view(sentry).damage, 1);
}

#[test]
fn tolarian_terror_only_reduces_generic_cost_and_requires_ward_payment() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let terror = put(&mut game, player, "Tolarian Terror", Zone::Hand);
    let counted = put(&mut game, player, "Opt", Zone::Graveyard);
    put(&mut game, player, "Divination", Zone::Graveyard);
    put(&mut game, player, "Hearth Elemental", Zone::Graveyard);
    put(&mut game, opponent, "Shock", Zone::Graveyard);
    let blue_generic = [0, 1, 0, 0, 0, 4];
    game.state.players[player.index()].mana = blue_generic;
    let announce = Action::AnnounceCast { card: terror };
    let mut no_blue = game.clone();
    no_blue.state.players[player.index()].mana = [0, 0, 0, 0, 0, 5];
    reject(&mut no_blue, announce.clone());
    let mut less_discount = game.clone();
    less_discount.move_object(counted, Zone::Exile);
    reject(&mut less_discount, announce.clone());

    act(&mut game, announce);
    let cost = game.mana_payment_domain().unwrap();
    assert_eq!(cost.required, [0, 1, 0, 0, 0, 0]);
    assert_eq!(cost.generic, 4);
    act(
        &mut game,
        Action::PayCosts {
            payment: blue_generic,
        },
    );
    settle(&mut game);
    assert_eq!(stats(&game, terror), (5, 5));
    let bounce = put(&mut game, opponent, "Unsummon", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, bounce, Some(Target::Card(terror)));
    pass_pair(&mut game);
    let cost = game.observe(opponent).resolution_payment.unwrap();
    assert_eq!(cost.cost.generic, 2);
    assert_eq!(cost.payer, opponent);
    let mut paid = game.clone();
    indexed_twin(
        &mut paid,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    settle(&mut paid);
    assert_eq!(paid.object_view(terror).zone, Zone::Hand);
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert!(game.on_battlefield(terror));
    assert_eq!(game.object_view(bounce).zone, Zone::Graveyard);
}

#[test]
fn essence_scatter_and_negate_use_complementary_spell_types() {
    let caster = Player::P0;
    let rival = caster.other();
    for (name, creature) in [("Gingerbrute", true), ("Doubling Season", false)] {
        let mut game = scenario(caster);
        let spell = put(&mut game, caster, name, Zone::Hand);
        let scatter = put(&mut game, rival, "Essence Scatter", Zone::Hand);
        let negate = put(&mut game, rival, "Negate", Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        let (right, wrong) = if creature {
            (scatter, negate)
        } else {
            (negate, scatter)
        };
        reject(&mut game, Action::AnnounceCast { card: wrong });
        cast(&mut game, right, Some(Target::Spell(spell)));
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    }

    let mut game = scenario(caster);
    let dragon = put(&mut game, caster, "Shivan Dragon", Zone::Battlefield);
    let scatter = put(&mut game, rival, "Essence Scatter", Zone::Hand);
    let negate = put(&mut game, rival, "Negate", Zone::Hand);
    act(
        &mut game,
        Action::Activate {
            card: dragon,
            ability: 0,
            target: None,
            payment: [0, 0, 0, 1, 0, 0],
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, Action::Pass);
    for card in [scatter, negate] {
        reject(&mut game, Action::AnnounceCast { card });
    }
}

#[test]
fn bite_down_uses_live_power_and_can_damage_an_opposing_planeswalker() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Bite Down", Zone::Hand);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let walker = put(
        &mut game,
        opponent,
        "Chandra, Flameshaper",
        Zone::Battlefield,
    );
    let friendly = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 5);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, target(creature));
    reject(&mut game, target(friendly));
    act(&mut game, target(walker));
    finish_targets(&mut game);
    pay(&mut game);

    let mut invalid = game.clone();
    invalid.move_object(creature, Zone::Exile);
    settle(&mut invalid);
    assert_eq!(invalid.counter_count(walker, CounterKind::Loyalty), 5);

    game.add_counter(creature, CounterKind::PlusOne, 1);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);
    assert_eq!(game.object_view(creature).damage, 0);
}

#[test]
fn resolute_flash_creates_the_exact_soldier_and_redeemer_counts_it() {
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(opponent);
        put(&mut game, player, "Serra Redeemer", Zone::Battlefield);
        let enemy = put(&mut game, opponent, "Grizzly Bears", Zone::Hand);
        let resolute = put(&mut game, player, "Resolute Reinforcements", Zone::Hand);
        cast(&mut game, enemy, None);
        settle(&mut game);
        assert_eq!(game.counter_count(enemy, CounterKind::PlusOne), 0);
        act(&mut game, Action::Pass);
        cast(&mut game, resolute, None);
        for _ in 0..24 {
            if game.state.pending == Pending::Priority
                && game.state.stack.is_empty()
                && game.state.resolving.is_none()
            {
                break;
            }
            if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
                choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
            } else {
                act(&mut game, Action::Pass);
            }
        }
        let tokens: Vec<_> = game.controlled_token_ids(player).collect();
        assert_eq!(tokens.len(), 1);
        let token = game.object_view(tokens[0]);
        assert_eq!(token.card, Card::from_catalogue_id(5318));
        assert_eq!(token.colors, 1);
        assert!(token.has_subtype("Soldier"));
        assert_eq!(game.counter_count(token.id, CounterKind::PlusOne), 2);
        assert_eq!(game.counter_count(resolute, CounterKind::PlusOne), 2);
        assert_eq!(stats(&game, token.id), (3, 3));
    }
}

#[test]
fn the_five_shared_basics_each_add_their_printed_type_to_domain() {
    let player = Player::P0;
    let mut game = scenario(player);
    for (index, name) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
        .into_iter()
        .enumerate()
    {
        game.state.land_played = false;
        let land = put(&mut game, player, name, Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        let view = game.object_view(land);
        assert!(view.card.is_basic_land() && view.has_subtype(name));
        assert_eq!(
            game.stat_value(StatValue::ControllerDomain, view.reference, player),
            (index + 1) as i128
        );
    }
}
