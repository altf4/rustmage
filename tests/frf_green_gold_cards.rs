//! Green and multicolor Fate Reforged cards.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn begin(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.give_priority();
    game.prepare_triggers();
}

fn attack(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn activate(game: &mut Game, source: CardId, slot: u16) {
    choose(game, |action| {
        matches!(action,
            Action::Activate { card, ability, .. } | Action::AnnounceActivate { card, ability, .. }
            if *card == source && *ability == slot
        )
    });
    if game.state.announcing.is_some() {
        pay(game);
    }
}

fn counters(game: &Game, card: CardId) -> u64 {
    game.counter_count(card, CounterKind::PlusOne)
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn turn_up(game: &mut Game, id: CardId) {
    let exact = game.object_ref(id);
    choose(
        game,
        |action| matches!(action, Action::BeginFaceUp { object, .. } if *object == exact),
    );
    choose(game, |action| matches!(action, Action::PayFaceUp { .. }));
    assert_eq!(game.object_ref(id), exact);
    assert!(!game.is_face_down(exact));
}

#[test]
fn abzan_beastmaster_draws_for_a_tie_gained_in_response_to_its_upkeep_trigger() {
    let mut game = scenario(P);
    put(&mut game, P, "Abzan Beastmaster", Zone::Battlefield);
    put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    begin(&mut game, Step::Upkeep);
    assert_eq!(game.state.stack.len(), 1);
    let mut losing = game.clone();
    settle(&mut losing);
    assert_eq!(losing.state.players[0].cards_drawn_this_turn, 0);
    let top = put(&mut game, P, "Bear Cub", Zone::Library);
    put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
}

#[test]
fn arashin_war_beast_manifests_once_when_it_damages_two_blockers() {
    let mut game = scenario(P);
    let top = put(&mut game, P, "Hill Giant", Zone::Library);
    let attacker = put(&mut game, P, "Arashin War Beast", Zone::Battlefield);
    let a = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    attack(&mut game, &[attacker]);
    passes(&mut game);
    for blocker in [a, b] {
        act(&mut game, Action::Block { attacker, blocker });
    }
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    act(
        &mut game,
        Action::AssignDamage {
            target: Target::Card(a),
            amount: 3,
        },
    );
    if game.state.pending == Pending::Damage {
        act(
            &mut game,
            Action::AssignDamage {
                target: Target::Card(b),
                amount: 3,
            },
        );
    }
    for blocker in [a, b] {
        assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
    }
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(game.observe(P).face_down_permanents.len(), 1);
    assert!(game.is_face_down(game.object_ref(top)));
    assert_eq!(stats(&game, top), (2, 2));
}

#[test]
fn formless_nurturing_and_wildcall_keep_the_manifest_counters_through_turn_up() {
    for (name, value, amount) in [
        ("Formless Nurturing", None, 1),
        ("Wildcall", Some(0), 0),
        ("Wildcall", Some(3), 3),
    ] {
        let mut game = scenario(Q);
        let top = put(&mut game, Q, "Hill Giant", Zone::Library);
        let card = put(&mut game, Q, name, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card });
        if let Some(value) = value {
            act(&mut game, Action::ChooseX { value });
        }
        pay(&mut game);
        settle(&mut game);
        let row = game.observe(P).face_down_permanents[0];
        assert_eq!(row.object, game.object_ref(top));
        assert_eq!(row.cause, FaceDownCause::Manifest);
        assert_eq!(row.underlying, None);
        assert_eq!(counters(&game, top), amount);
        let size = 2 + i128::from(amount);
        assert_eq!(stats(&game, top), (size, size));
        turn_up(&mut game, top);
        assert_eq!(stats(&game, top), (size + 1, size + 1));
        assert_eq!(counters(&game, top), amount);
    }
}

#[test]
fn temur_war_shaman_manifests_on_entry_then_offers_the_turned_creature_a_fight() {
    let mut game = scenario(P);
    let opponent = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    let top = put(&mut game, P, "Hill Giant", Zone::Library);
    let shaman = put(&mut game, P, "Temur War Shaman", Zone::Hand);
    cast(&mut game, shaman, None);
    settle(&mut game);
    assert!(game.is_face_down(game.object_ref(top)));
    turn_up(&mut game, top);
    reject(&mut game, target(shaman));
    act(&mut game, target(opponent));
    let mut gone = game.clone();
    gone.move_object(top, Zone::Hand);
    settle(&mut gone);
    assert_eq!(gone.object_view(opponent).damage, 0);
    passes(&mut game);
    for accept in [false, true] {
        let mut fork = game.clone();
        act(&mut fork, Action::ChooseOptional { accept });
        settle(&mut fork);
        assert_eq!(
            fork.object_view(opponent).damage,
            if accept { 3 } else { 0 }
        );
    }
}

#[test]
fn whisperwood_elemental_end_step_and_sacrifice_only_reward_the_face_up_nontokens() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Whisperwood Elemental", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let hidden = put(&mut game, P, "Hill Giant", Zone::Library);
    let token = game.create_token_batch_capture(P, Card::DrakeToken, 1, false, None, true)[0];
    begin(&mut game, Step::End);
    settle(&mut game);
    assert!(game.is_face_down(game.object_ref(hidden)));
    activate(&mut game, source, 0);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    settle(&mut game);
    let late = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let top = put(&mut game, P, "Shock", Zone::Library);
    let moves = game.move_objects_raw(&[bear, hidden, token.card, late], Zone::Graveyard);
    game.finish_zone_events(&moves, &[]);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert!(game.is_face_down(game.object_ref(top)));
    assert_eq!(game.observe(Q).face_down_permanents.len(), 1);
}

#[test]
fn sudden_reclamation_mills_four_before_a_mandatory_distinct_pair_from_the_whole_graveyard() {
    let mut game = scenario(P);
    let old = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let fifth = put(&mut game, P, "Aegis Turtle", Zone::Library);
    let other = put(&mut game, P, "Bear Cub", Zone::Library);
    let land = put(&mut game, P, "Mountain", Zone::Library);
    let another = put(&mut game, P, "Island", Zone::Library);
    let spell = put(&mut game, P, "Shock", Zone::Library);
    let source = put(&mut game, P, "Sudden Reclamation", Zone::Hand);
    cast(&mut game, source, None);
    passes(&mut game);
    assert_eq!(game.object_view(fifth).zone, Zone::Library);
    for card in [other, land, another, spell] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    let pick = |card| Action::SelectGraveyardReturn {
        object: game.object_ref(card),
    };
    let [first, wrong, second] = [old, other, land].map(pick);
    reject(&mut game, Action::FinishEffectChoice);
    act(&mut game, first);
    assert_eq!(game.object_view(old).zone, Zone::Graveyard);
    reject(&mut game, wrong);
    act(&mut game, second);
    settle(&mut game);
    for card in [old, land] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    for card in [source, other, another, spell] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn grim_contest_uses_both_current_toughness_values_and_requires_both_targets() {
    let mut game = scenario(P);
    let turtle = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    let bear = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let card = put(&mut game, P, "Grim Contest", Zone::Hand);
    announce(&mut game, card, &[Target::Card(turtle), Target::Card(bear)]);
    let mut gone = game.clone();
    gone.move_object(bear, Zone::Exile);
    settle(&mut gone);
    assert_eq!(gone.object_view(turtle).damage, 0);
    game.set_counters(bear, Counters::of(CounterKind::PlusOne, 3));
    settle(&mut game);
    for card in [bear, turtle] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
}

fn order_triggers(game: &mut Game) {
    for _ in 0..4 {
        if !matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(game, |a| matches!(a, Action::PutTrigger { .. }));
    }
}

fn advance_to(game: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if done(game) {
            return;
        }
        choose(game, |a| {
            matches!(
                a,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("expected a step within two turns");
}

#[test]
fn cached_defenses_and_sandsteppe_mastodon_bolster_the_current_minimum_including_self() {
    for (name, amount) in [("Cached Defenses", 3), ("Sandsteppe Mastodon", 5)] {
        let mut game = scenario(P);
        let foe = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);
        let card = put(&mut game, P, name, Zone::Hand);
        cast(&mut game, card, None);
        if name == "Sandsteppe Mastodon" {
            passes(&mut game);
            assert!(game.keywords(card).contains(Keywords::REACH));
            let mut alone = game.clone();
            settle(&mut alone);
            assert_eq!(stats(&alone, card), (10, 10));
        }
        let recipient = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        settle(&mut game);
        assert_eq!(counters(&game, recipient), amount);
        assert_eq!(counters(&game, foe), 0);
        assert_eq!(counters(&game, card), 0);
    }
}

#[test]
fn map_the_wastes_searches_for_a_basic_then_bolsters_even_after_finding_nothing() {
    let mut game = scenario(P);
    let land = put(&mut game, P, "Island", Zone::Library);
    let dual = put(&mut game, P, "Hallowed Fountain", Zone::Library);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let map = put(&mut game, P, "Map the Wastes", Zone::Hand);
    cast(&mut game, map, None);
    passes(&mut game);
    assert!(game.observe(Q).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: dual });
    for find in [false, true] {
        let mut fork = game.clone();
        if find {
            act(&mut fork, Action::ChooseSearch { card: land });
        }
        act(&mut fork, Action::FinishSearch);
        assert_ne!(fork.state.rng, game.state.rng);
        assert_eq!(
            fork.object_view(land).zone,
            if find {
                Zone::Battlefield
            } else {
                Zone::Library
            }
        );
        assert_eq!(fork.object_view(land).tapped, find);
        let object = fork.object_ref(bear);
        act(&mut fork, Action::ChooseEffectObject { object });
        settle(&mut fork);
        assert_eq!(counters(&fork, bear), 1);
        assert_eq!(counters(&fork, other), 0);
    }
}

#[test]
fn atarka_gives_double_strike_to_each_attacking_dragon_for_two_damage_steps() {
    let mut game = scenario(P);
    game.state.players[1].life = 40;
    let atarka = put(&mut game, P, "Atarka, World Render", Zone::Battlefield);
    let dragon = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    let idle = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    assert!(
        game.keywords(atarka)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    attack(&mut game, &[atarka, dragon, bear]);
    order_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    let mut blinked = game.clone();
    blinked.move_object(dragon, Zone::Exile);
    blinked.move_object(dragon, Zone::Battlefield);
    settle(&mut blinked);
    assert!(!blinked.keywords(dragon).contains(Keywords::DOUBLE_STRIKE));
    settle(&mut game);
    for id in [atarka, dragon, idle, bear] {
        assert_eq!(
            game.keywords(id).contains(Keywords::DOUBLE_STRIKE),
            id == atarka || id == dragon
        );
    }
    advance_to(&mut game, |g| g.state.players[1].life < 40);
    assert_eq!(game.state.players[1].life, 29);
    advance_to(&mut game, |g| g.state.step == Step::EndCombat);
    assert_eq!(game.state.players[1].life, 16);
    advance_to(&mut game, |g| g.state.active == Q);
    assert!(!game.keywords(atarka).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn dromoka_recomputes_the_minimum_for_each_attacking_dragon() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Dromoka, the Eternal", Zone::Battlefield);
    let dragon = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    assert!(game.keywords(source).contains(Keywords::FLYING));
    attack(&mut game, &[source, dragon, bear]);
    order_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    passes(&mut game);
    assert_eq!(counters(&game, bear), 2);
    assert_eq!(counters(&game, giant), 0);
    settle(&mut game);
    assert_eq!(counters(&game, bear), 2);
    assert_eq!(counters(&game, giant), 2);
}

#[test]
fn kolaghan_dashes_for_its_normal_price_and_pumps_the_whole_team_per_dragon() {
    let mut game = scenario(P);
    let card = put(&mut game, P, "Kolaghan, the Storm's Fury", Zone::Hand);
    let dragon = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    let bench = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let opponent = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.state.players[0].mana = [0, 0, 1, 1, 0, 3];
    let mut ordinary = game.clone();
    cast(&mut ordinary, card, None);
    settle(&mut ordinary);
    assert_eq!(ordinary.state.players[0].mana, [0; 6]);
    assert!(!ordinary.keywords(card).contains(Keywords::HASTE));
    assert!(ordinary.observe(P).delayed_returns.is_empty());

    let object = game.object_ref(card);
    act(
        &mut game,
        Action::AnnounceDash {
            object,
            face: CastFace::Normal,
            origin: PaidCastOrigin::Ordinary,
            flash_surcharge: false,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[0].mana, [0; 6]);
    assert!(
        game.keywords(card)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    assert_eq!(
        game.observe(P).delayed_returns[0].returning.object,
        game.object_ref(card)
    );
    attack(&mut game, &[card, dragon]);
    order_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    passes(&mut game);
    let late = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    settle(&mut game);
    assert_eq!(stats(&game, card), (6, 5));
    assert_eq!(stats(&game, dragon), (7, 5));
    assert_eq!(stats(&game, bench), (4, 2));
    assert_eq!(stats(&game, late), (3, 2));
    assert_eq!(stats(&game, opponent), (2, 2));
    advance_to(&mut game, |g| g.state.step == Step::End);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Hand);
}

#[test]
fn ojutai_taps_only_an_opposing_nonland_and_skips_exactly_the_next_untap() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Ojutai, Soul of Winter", Zone::Battlefield);
    let land = put(&mut game, Q, "Forest", Zone::Battlefield);
    let artifact = put(&mut game, Q, "Short Bow", Zone::Battlefield);
    assert!(
        game.keywords(source)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    attack(&mut game, &[source]);
    assert!(!game.object_view(source).tapped);
    reject(&mut game, target(land));
    reject(&mut game, target(source));
    act(&mut game, target(artifact));
    for already_tapped in [false, true] {
        let mut fork = game.clone();
        fork.state.objects[artifact as usize].tapped = already_tapped;
        settle(&mut fork);
        assert!(fork.object_view(artifact).tapped);
        fork.move_object(source, Zone::Exile);
        advance_to(&mut fork, |g| {
            g.state.active == Q && g.state.step == Step::Upkeep
        });
        assert!(fork.object_view(artifact).tapped);
        advance_to(&mut fork, |g| g.state.active == P);
        advance_to(&mut fork, |g| {
            g.state.active == Q && g.state.step == Step::Upkeep
        });
        assert!(!fork.object_view(artifact).tapped);
    }
}

#[test]
fn silumgar_keeps_the_defending_player_even_when_the_attacked_planeswalker_leaves() {
    let mut game = scenario(Q);
    let source = put(
        &mut game,
        Q,
        "Silumgar, the Drifting Death",
        Zone::Battlefield,
    );
    let dragon = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let walker = put(
        &mut game,
        P,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
    let defender = game.object_ref(walker);
    assert!(
        game.keywords(source)
            .contains(Keywords::FLYING.union(Keywords::HEXPROOF))
    );
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: source,
            defender,
        },
    );
    act(&mut game, Action::Attack { card: dragon });
    act(&mut game, Action::FinishAttackers);
    order_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    game.move_object(walker, Zone::Exile);
    passes(&mut game);
    assert_eq!(stats(&game, bear), (1, 1));
    let late = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(stats(&game, late), (2, 2));
    assert_eq!(stats(&game, dragon), (5, 5));
}

#[test]
fn abzan_kin_guard_rechecks_its_controllers_white_and_black_permanents() {
    let mut game = scenario(P);
    let guard = put(&mut game, P, "Abzan Kin-Guard", Zone::Battlefield);
    put(&mut game, Q, "Sengir Vampire", Zone::Battlefield);
    put(&mut game, P, "Plains", Zone::Battlefield);
    assert!(!game.keywords(guard).contains(Keywords::LIFELINK));
    for name in ["Glorious Anthem", "Sengir Vampire"] {
        let enabler = put(&mut game, P, name, Zone::Battlefield);
        assert!(game.keywords(guard).contains(Keywords::LIFELINK));
        game.move_object(enabler, Zone::Graveyard);
        assert!(!game.keywords(guard).contains(Keywords::LIFELINK));
    }
}

#[test]
fn battlefront_krushok_limits_blocks_on_itself_and_allies_with_plus_one_counters() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Battlefront Krushok", Zone::Battlefield);
    let ally = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let a = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let b = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    for card in [ally, a] {
        game.set_counters(card, Counters::of(CounterKind::PlusOne, 1));
    }
    game.set_counters(other, Counters::of(CounterKind::Charge, 1));
    assert!(!game.keywords(a).contains(Keywords::MAX_ONE_BLOCKER));
    for attacker in [source, ally, other] {
        let mut fork = game.clone();
        attack(&mut fork, &[attacker]);
        passes(&mut fork);
        act(
            &mut fork,
            Action::Block {
                attacker,
                blocker: a,
            },
        );
        let second = Action::Block {
            attacker,
            blocker: b,
        };
        if attacker == other {
            act(&mut fork, second);
        } else {
            reject(&mut fork, second);
        }
    }
    game.move_object(source, Zone::Exile);
    assert!(!game.keywords(ally).contains(Keywords::MAX_ONE_BLOCKER));
}

#[test]
fn destructor_dragon_dies_and_can_destroy_either_players_noncreature_permanent() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Destructor Dragon", Zone::Battlefield);
    assert!(game.keywords(source).contains(Keywords::FLYING));
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let equipment = put(&mut game, Q, "Short Bow", Zone::Battlefield);
    let creature = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let removal = put(&mut game, P, "Murder", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(source)));
    passes(&mut game);
    reject(&mut game, target(creature));
    for victim in [land, equipment] {
        let mut fork = game.clone();
        act(&mut fork, target(victim));
        settle(&mut fork);
        assert_eq!(fork.object_view(victim).zone, Zone::Graveyard);
    }
}

#[test]
fn fruit_of_the_first_tree_rewards_the_aura_controller_for_the_last_known_toughness() {
    let mut game = scenario(P);
    let bear = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut game, P, "Fruit of the First Tree", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(bear))
    );
    game.set_counters(bear, Counters::of(CounterKind::PlusOne, 2));
    let mut exiled = game.clone();
    exiled.move_object(bear, Zone::Exile);
    exiled.state_based_actions();
    exiled.give_priority();
    exiled.prepare_triggers();
    settle(&mut exiled);
    assert_eq!(exiled.state.players[0].life, 20);
    assert_eq!(exiled.state.players[0].cards_drawn_this_turn, 0);

    let removal = put(&mut game, P, "Murder", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(game.state.players[0].life, 24);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 4);
    assert_eq!(game.state.players[1].life, 20);
    assert_eq!(game.state.players[1].cards_drawn_this_turn, 0);
}

#[test]
fn shamanic_revelation_draws_for_every_ally_but_gains_four_only_for_power_four_or_greater() {
    let mut game = scenario(Q);
    put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    let spell = put(&mut game, Q, "Shamanic Revelation", Zone::Hand);
    cast(&mut game, spell, None);
    let mut empty = game.clone();
    settle(&mut empty);
    assert_eq!(empty.state.players[1].cards_drawn_this_turn, 0);
    assert_eq!(empty.state.players[1].life, 20);
    for name in ["Hill Giant", "Air Elemental", "Shivan Dragon"] {
        put(&mut game, Q, name, Zone::Battlefield);
    }
    settle(&mut game);
    assert_eq!(game.state.players[1].cards_drawn_this_turn, 3);
    assert_eq!(game.state.players[1].life, 28);
}

#[test]
fn winds_of_qal_sisma_fixes_its_ferocious_branch_at_resolution_for_both_sides_of_a_block() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let enabler = put(&mut game, P, "Air Elemental", Zone::Battlefield);
    attack(&mut game, &[attacker]);
    passes(&mut game);
    act(&mut game, Action::Block { attacker, blocker });
    act(&mut game, Action::FinishBlockers);
    game.state.players[0].mana = [0, 0, 0, 0, 1, 1];
    let spell = put(&mut game, P, "Winds of Qal Sisma", Zone::Hand);
    cast(&mut game, spell, None);
    for ferocious in [false, true] {
        let mut fork = game.clone();
        if !ferocious {
            fork.move_object(enabler, Zone::Exile);
        }
        settle(&mut fork);
        if ferocious {
            fork.move_object(enabler, Zone::Exile);
        }
        advance_to(&mut fork, |g| g.state.step == Step::EndCombat);
        assert_eq!(fork.object_view(attacker).zone, Zone::Battlefield);
        assert_eq!(fork.object_view(attacker).damage, 0);
        assert_eq!(
            fork.object_view(blocker).zone,
            if ferocious {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

fn cast_siege(game: &mut Game, card: CardId, mode: u16) {
    cast(game, card, None);
    passes(game);
    let value = EntryChoiceValue::NamedMode(mode);
    act(game, Action::ChooseEntryValue { value });
    settle(game);
    assert_eq!(game.object_view(card).entry_choice, Some(value));
}

#[test]
fn frontier_siege_rechooses_between_green_mana_each_main_and_fights_for_flying_entrants() {
    let mut game = scenario(P);
    let enemy = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    let siege = put(&mut game, P, "Frontier Siege", Zone::Hand);
    cast_siege(&mut game, siege, 0);
    let first = put(&mut game, P, "Air Elemental", Zone::Hand);
    cast(&mut game, first, None);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).damage, 0);
    for (active, step, expected) in [
        (P, Step::Main1, 2),
        (P, Step::Main2, 2),
        (Q, Step::Main1, 0),
    ] {
        let mut fork = game.clone();
        fork.state.players[0].mana = [0; 6];
        fork.state.active = active;
        begin(&mut fork, step);
        settle(&mut fork);
        assert_eq!(fork.state.players[0].mana, [0, 0, 0, 0, expected, 0]);
    }

    game.move_object(siege, Zone::Hand);
    game.state.players[0].mana = [8; 6];
    cast_siege(&mut game, siege, 1);
    let remaining = game.state.players[0].mana;
    begin(&mut game, Step::Main2);
    settle(&mut game);
    assert_eq!(game.state.players[0].mana, remaining);
    let ground = put(&mut game, P, "Bear Cub", Zone::Hand);
    cast(&mut game, ground, None);
    settle(&mut game);
    let flyer = put(&mut game, P, "Air Elemental", Zone::Hand);
    cast(&mut game, flyer, None);
    passes(&mut game);
    reject(&mut game, target(ground));
    act(&mut game, target(enemy));
    for (accept, removed) in [(false, false), (true, true), (true, false)] {
        let mut fork = game.clone();
        if removed {
            fork.move_object(flyer, Zone::Exile);
        }
        passes(&mut fork);
        act(&mut fork, Action::ChooseOptional { accept });
        settle(&mut fork);
        assert_eq!(
            fork.object_view(enemy).damage,
            if accept && !removed { 4 } else { 0 }
        );
    }
}

#[test]
fn ruthless_instincts_checks_attack_status_and_applies_only_the_chosen_combat_mode() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.state.objects[idle as usize].tapped = true;
    attack(&mut game, &[attacker]);
    let card = put(&mut game, P, "Ruthless Instincts", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card });
    for (mode, legal, wrong) in [(0, idle, attacker), (1, attacker, idle)] {
        let mut fork = game.clone();
        act(&mut fork, Action::ChooseMode { mode });
        reject(&mut fork, target(wrong));
        act(&mut fork, target(legal));
        pay(&mut fork);
        settle(&mut fork);
        let defense = Keywords::REACH.union(Keywords::DEATHTOUCH);
        assert_eq!(fork.keywords(idle).contains(defense), mode == 0);
        assert_eq!(fork.object_view(idle).tapped, mode == 1);
        assert_eq!(
            fork.keywords(attacker).contains(Keywords::TRAMPLE),
            mode == 1
        );
        assert_eq!(
            stats(&fork, attacker),
            if mode == 1 { (4, 4) } else { (2, 2) }
        );
        advance_to(&mut fork, |g| g.state.active == Q);
        assert!(!fork.keywords(idle).intersects(defense));
        assert!(!fork.keywords(attacker).contains(Keywords::TRAMPLE));
        assert_eq!(stats(&fork, attacker), (2, 2));
    }
}

#[test]
fn temur_sabertooth_only_gains_indestructible_after_returning_another_controlled_creature() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Temur Sabertooth", Zone::Battlefield);
    let foreign = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.state.players[0].mana = [0, 0, 0, 0, 1, 1];
    activate(&mut game, source, 0);
    assert_eq!(game.state.players[0].mana, [0; 6]);
    let mut alone = game.clone();
    settle(&mut alone);
    assert!(!alone.keywords(source).contains(Keywords::INDESTRUCTIBLE));

    let stolen = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.change_controller(game.object_ref(stolen), P);
    let mut blinked = game.clone();
    blinked.move_object(source, Zone::Exile);
    blinked.move_object(source, Zone::Battlefield);
    let object = game.object_ref(stolen);
    passes(&mut blinked);
    act(&mut blinked, Action::ChooseEffectObject { object });
    settle(&mut blinked);
    assert!(!blinked.keywords(source).contains(Keywords::INDESTRUCTIBLE));

    passes(&mut game);
    for wrong in [source, foreign] {
        let object = game.object_ref(wrong);
        reject(&mut game, Action::ChooseEffectObject { object });
    }
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert!(!decline.keywords(source).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(decline.object_view(stolen).zone, Zone::Battlefield);

    act(&mut game, Action::ChooseEffectObject { object });
    settle(&mut game);
    assert!(game.keywords(source).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(game.object_view(stolen).zone, Zone::Hand);
    assert_eq!(game.object_view(stolen).owner, Q);
    advance_to(&mut game, |g| g.state.active == Q);
    assert!(!game.keywords(source).contains(Keywords::INDESTRUCTIBLE));
}

fn pay_warden(game: &mut Game, card: CardId, ability: u16, white: u16) {
    let symbols = u32::from(ability + 1);
    let payment = [
        u32::from(white),
        0,
        symbols - u32::from(white),
        0,
        0,
        symbols,
    ];
    game.state.players[0].mana = payment;
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    act(game, Action::ChooseActivationCost { cost: white });
    act(game, Action::PayCosts { payment });
    assert_eq!(game.state.players[0].mana, [0; 6]);
}

#[test]
fn warden_of_the_first_tree_pays_every_hybrid_split_and_checks_each_type_on_resolution() {
    let mut game = scenario(P);
    let card = put(&mut game, P, "Warden of the First Tree", Zone::Battlefield);
    let gifts = Keywords::LIFELINK.union(Keywords::TRAMPLE);
    pay_warden(&mut game, card, 1, 1);
    settle(&mut game);
    pay_warden(&mut game, card, 2, 2);
    settle(&mut game);
    assert_eq!(stats(&game, card), (1, 1));
    assert!(!game.keywords(card).intersects(gifts));
    for whites in 0..=3 {
        let mut fork = game.clone();
        pay_warden(&mut fork, card, 0, whites % 2);
        settle(&mut fork);
        assert_eq!(stats(&fork, card), (3, 3));
        assert!(fork.has_subtype(card, "Human") && fork.has_subtype(card, "Warrior"));
        assert!(!fork.has_subtype(card, "Spirit"));

        // Paying for the final stage first works if the creature becomes a Spirit in response.
        pay_warden(&mut fork, card, 2, whites);
        pay_warden(&mut fork, card, 1, whites % 3);
        passes(&mut fork);
        assert_eq!(stats(&fork, card), (3, 3));
        for kind in ["Human", "Warrior", "Spirit"] {
            assert!(fork.has_subtype(card, kind));
        }
        assert!(fork.keywords(card).contains(gifts));
        settle(&mut fork);
        assert_eq!(stats(&fork, card), (8, 8));
        pay_warden(&mut fork, card, 2, 1);
        settle(&mut fork);
        assert_eq!(counters(&fork, card), 10);
        pay_warden(&mut fork, card, 0, 0);
        settle(&mut fork);
        assert!(!fork.has_subtype(card, "Spirit"));
        advance_to(&mut fork, |g| g.state.active == Q);
        assert_eq!(stats(&fork, card), (13, 13));
        assert!(fork.keywords(card).contains(gifts));
        fork.move_object(card, Zone::Exile);
        fork.move_object(card, Zone::Battlefield);
        assert_eq!(stats(&fork, card), (1, 1));
        assert!(!fork.keywords(card).intersects(gifts));
    }
}

#[test]
fn yasova_dragonclaw_requires_less_power_and_a_hybrid_payment_for_temporary_control() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Yasova Dragonclaw", Zone::Battlefield);
    let equal = put(&mut game, Q, "Air Elemental", Zone::Battlefield);
    let ally = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.state.objects[victim as usize].tapped = true;
    assert!(game.keywords(source).contains(Keywords::TRAMPLE));
    begin(&mut game, Step::BeginCombat);
    reject(&mut game, target(ally));
    reject(&mut game, target(equal));
    act(&mut game, target(victim));
    let mut too_big = game.clone();
    too_big.set_counters(victim, Counters::of(CounterKind::PlusOne, 1));
    settle(&mut too_big);
    assert_eq!(too_big.object_view(victim).controller, Q);

    let mut decline = game.clone();
    passes(&mut decline);
    reject(
        &mut decline,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.object_view(victim).controller, Q);
    assert!(decline.object_view(victim).tapped);

    for red in 0..=2 {
        let mut fork = game.clone();
        let payment = [0, 2 - red, 0, red, 0, 1];
        fork.state.players[0].mana = payment;
        if red == 1 {
            fork.set_counters(source, Counters::of(CounterKind::PlusOne, 1));
            fork.set_counters(victim, Counters::of(CounterKind::PlusOne, 1));
            fork.move_object(source, Zone::Exile);
        }
        passes(&mut fork);
        act(&mut fork, Action::PayResolutionMana { payment });
        settle(&mut fork);
        assert_eq!(fork.state.players[0].mana, [0; 6]);
        assert_eq!(fork.object_view(victim).controller, P);
        assert!(!fork.object_view(victim).tapped);
        assert!(fork.keywords(victim).contains(Keywords::HASTE));
        advance_to(&mut fork, |g| g.state.active == Q);
        assert_eq!(fork.object_view(victim).controller, Q);
        assert!(!fork.keywords(victim).contains(Keywords::HASTE));
    }
}
