//! Actual Streets of New Capenna spells and abilities, backed by the shared engine scenarios.
use crate::support::*;
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use rustmage_core::rng::Rng;

fn find_action(game: &mut Game, predicate: impl Fn(&Action) -> bool) {
    for _ in 0..24 {
        game.prepare_triggers();
        if game.legal_actions().iter().any(&predicate) {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("missing card action in {:?}", game.state.pending);
}

fn drain(game: &mut Game) {
    for _ in 0..32 {
        game.prepare_triggers();
        if game.state.pending == Pending::Priority
            && game.state.stack.is_empty()
            && game.state.pending_triggers.is_empty()
            && game.state.resolving.is_none()
        {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::PutTrigger { .. } | Action::Pass)
        });
    }
    panic!("card resolution exceeded action budget");
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn pay_if_pending(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn choose_optional(game: &mut Game, accept: bool) {
    let action = Action::ChooseOptional { accept };
    find_action(game, |candidate| *candidate == action);
    act(game, action);
}

fn discard(game: &mut Game, card: CardId) {
    let action = Action::Discard { card };
    find_action(game, |candidate| *candidate == action);
    act(game, action);
}

fn play_mode(game: &mut Game, spell: CardId, mode: u16, target: Target) {
    act(game, Action::AnnounceCast { card: spell });
    act(game, Action::ChooseMode { mode });
    act(game, Action::ChooseTarget { target });
    pay_if_pending(game);
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn tokens(game: &Game, player: Player, subtype: &str) -> Vec<CardId> {
    game.observe(player)
        .objects
        .into_iter()
        .filter(|object| {
            object.zone == Zone::Battlefield
                && object.controller == player
                && object.is_token()
                && game.has_subtype(object.id, subtype)
        })
        .map(|object| object.id)
        .collect()
}

fn casualty(game: &mut Game, payment: CardId, minimum: u16, spell_target: Option<CardId>) {
    assert_eq!(
        game.observe(game.actor().unwrap()).casualty_declarations[0]
            .grant
            .minimum,
        minimum
    );
    act(game, Action::ChooseCasualty { pay: true });
    if let Some(card) = spell_target {
        act(game, target(card));
    }
    pay(game);
    let clause = game
        .observe(game.actor().unwrap())
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| !row.paid && row.clause == CastCostClause::Casualty(0))
        .unwrap();
    act(
        game,
        Action::ChooseCastCost {
            clause: clause.try_into().unwrap(),
        },
    );
    let object = game.object_ref(payment);
    act(game, Action::PayCasualty { object });
    if spell_target.is_some() {
        find_action(game, |action| matches!(action, Action::FinishStackTargets));
        act(game, Action::FinishStackTargets);
    }
}

#[test]
fn angel_and_professional_distinguish_prevention_from_its_mill_addition() {
    let p = Player::P0;
    let mut game = scenario(p);
    let angel = put(&mut game, p, "Angel of Suffering", Zone::Battlefield);
    assert!(game.keywords(angel).contains(Keywords::FLYING));
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(p)));
    drain(&mut game);
    assert_eq!(game.state.players[p.index()].life, 20);
    assert_eq!(game.state.players[p.index()].library.len(), 4);

    let professional = put(&mut game, p, "Call In a Professional", Zone::Hand);
    cast(&mut game, professional, Some(Target::Player(p)));
    drain(&mut game);
    assert_eq!(game.state.players[p.index()].life, 17);
    assert!(game.state.players[p.index()].library.is_empty());
    for player in [p, p.other()] {
        let view = game.observe(player);
        assert!(view.life_gain_prohibited);
        assert!(
            view.players
                .iter()
                .all(|p| p.cannot_gain_life_until_cleanup)
        );
        let life = game.state.players[player.index()].life;
        game.gain_life(player, 2);
        assert_eq!(game.state.players[player.index()].life, life);
    }
    let locked = game.snapshot();
    game.finish_cleanup();
    let view = game.observe(p);
    assert!(!view.life_gain_prohibited);
    assert!(
        view.players
            .iter()
            .all(|player| !player.cannot_gain_life_until_cleanup)
    );
    game.gain_life(p, 2);
    assert_eq!(game.state.players[p.index()].life, 19);
    game.restore(&locked).unwrap();
    game.gain_life(p, 2);
    assert_eq!(game.state.players[p.index()].life, 17);
}

#[test]
fn connive_cards_and_launderer_require_their_printed_creature_and_graveyard_filters() {
    let p = Player::P0;
    for (name, strength, menace) in [
        ("Raffine's Silencer", (1, 1), false),
        ("Revel Ruiner", (3, 1), true),
    ] {
        let mut game = scenario(p);
        let source = put(&mut game, p, name, Zone::Hand);
        let chosen = put(&mut game, p, "Shock", Zone::Hand);
        let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        cast(&mut game, source, None);
        let mut land_branch = game.clone();
        let land = put(&mut land_branch, p, "Forest", Zone::Hand);
        discard(&mut land_branch, land);
        assert_eq!(stats(&land_branch, source), strength);
        discard(&mut game, chosen);
        assert_eq!(stats(&game, source), (strength.0 + 1, strength.1 + 1));
        assert_eq!(game.keywords(source).contains(Keywords::MENACE), menace);
        if !menace {
            game.move_object(source, Zone::Graveyard);
            find_action(&mut game, |action| *action == target(enemy));
            act(&mut game, target(enemy));
            drain(&mut game);
            assert_eq!(stats(&game, enemy), (1, 1));
        }
    }

    let mut game = scenario(p);
    let source = put(&mut game, p, "Body Launderer", Zone::Battlefield);
    let friendly = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let rogue = put(&mut game, p, "Revel Ruiner", Zone::Graveyard);
    let strong = put(&mut game, p, "Shadow of Mortality", Zone::Graveyard);
    let weak = put(&mut game, p, "Midnight Assassin", Zone::Graveyard);
    let discardable = put(&mut game, p, "Strangle", Zone::Hand);
    assert!(game.keywords(source).contains(Keywords::DEATHTOUCH));
    game.move_object(enemy, Zone::Graveyard);
    drain(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 0);
    game.move_object(friendly, Zone::Graveyard);
    discard(&mut game, discardable);
    assert_eq!(stats(&game, source), (4, 4));
    game.move_object(source, Zone::Graveyard);
    find_action(&mut game, |action| *action == target(weak));
    for illegal in [source, rogue, strong, enemy] {
        reject(&mut game, target(illegal));
    }
    act(&mut game, target(weak));
    drain(&mut game);
    assert_eq!(game.object_view(weak).zone, Zone::Battlefield);
    assert!(
        game.keywords(weak)
            .contains(Keywords::FLYING.union(Keywords::DEATHTOUCH))
    );
}

#[test]
fn graveyard_shift_admits_off_turn_casting_at_five_distinct_values_and_custodian_enters_tapped() {
    let p = Player::P0;
    let mut game = scenario(p);
    let shift = put(&mut game, p, "Graveyard Shift", Zone::Hand);
    let target_card = put(&mut game, p, "Crooked Custodian", Zone::Graveyard);
    for name in ["Forest", "Antagonize", "Strangle", "Midnight Assassin"] {
        put(&mut game, p, name, Zone::Graveyard);
    }
    let fifth = put(&mut game, p, "Demon's Due", Zone::Graveyard);
    game.state.active = p.other();
    game.state.step = Step::Upkeep;
    let mut four_values = game.clone();
    four_values.move_object(fifth, Zone::Exile);
    reject(&mut four_values, Action::AnnounceCast { card: shift });

    cast(&mut game, shift, Some(Target::Card(target_card)));
    game.move_object(fifth, Zone::Exile);
    drain(&mut game);
    assert_eq!(game.object_view(target_card).zone, Zone::Battlefield);
    assert!(game.object_view(target_card).tapped);
}

#[test]
fn fixed_casualty_thresholds_pay_once_and_cut_copies_the_paid_x() {
    let p = Player::P0;
    let mut game = scenario(p);
    let cut = put(&mut game, p, "Cut of the Profits", Zone::Hand);
    let sacrifice = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: cut });
    act(&mut game, Action::ChooseX { value: 2 });
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseCasualty { pay: false });
    pay(&mut declined);
    drain(&mut declined);
    assert_eq!(declined.state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(declined.state.players[p.index()].life, 18);

    act(&mut game, Action::ChooseCasualty { pay: true });
    pay(&mut game);
    let index = game
        .observe(p)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == CastCostClause::Casualty(0))
        .unwrap();
    act(
        &mut game,
        Action::ChooseCastCost {
            clause: index.try_into().unwrap(),
        },
    );
    let object = game.object_ref(sacrifice);
    act(&mut game, Action::PayCasualty { object });
    drain(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 4);
    assert_eq!(game.state.players[p.index()].life, 16);
    assert_eq!(game.state.players[p.index()].spells_cast_this_turn, 1);

    let mut game = scenario(p);
    let spell = put(&mut game, p, "Join the Maestros", Zone::Hand);
    let payer = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    casualty(&mut game, payer, 2, None);
    drain(&mut game);
    let ogres = tokens(&game, p, "Ogre");
    assert_eq!(ogres.len(), 2);
    for ogre in ogres {
        assert_eq!(stats(&game, ogre), (4, 3));
        assert!(game.has_subtype(ogre, "Warrior"));
    }
}

#[test]
fn sigil_observes_the_copy_hit_and_light_em_up_requires_creature_or_planeswalker() {
    let p = Player::P0;
    let mut game = scenario(p);
    let sigil = put(&mut game, p, "Grisly Sigil", Zone::Hand);
    let payer = put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
    let target_card = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.add_counter(target_card, CounterKind::PlusOne, 2);
    act(&mut game, Action::AnnounceCast { card: sigil });
    casualty(&mut game, payer, 1, Some(target_card));
    drain(&mut game);
    assert_eq!(game.object_view(target_card).damage, 4);
    assert_eq!(game.state.players[p.index()].life, 24);

    let mut game = scenario(p);
    let spell = put(&mut game, p, "Light 'Em Up", Zone::Hand);
    let payer = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let victim = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let shielded = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.add_counter(shielded, CounterKind::Shield, 1);
    act(&mut game, Action::AnnounceCast { card: spell });
    casualty(&mut game, payer, 2, Some(victim));
    drain(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(shielded, CounterKind::Shield), 1);
}

#[test]
fn illicit_shipment_requires_a_pick_and_dig_up_the_body_recovers_a_newly_milled_creature() {
    let p = Player::P0;
    let mut game = scenario(p);
    let shipment = put(&mut game, p, "Illicit Shipment", Zone::Hand);
    let payer = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let desired = [
        put(&mut game, p, "Strangle", Zone::Library),
        put(&mut game, p, "Antagonize", Zone::Library),
    ];
    act(&mut game, Action::AnnounceCast { card: shipment });
    casualty(&mut game, payer, 3, None);
    for chosen in desired {
        let action = Action::ChooseSearch { card: chosen };
        find_action(&mut game, |candidate| *candidate == action);
        reject(&mut game, Action::FinishSearch);
        assert!(
            game.observe(p.other())
                .objects
                .iter()
                .all(|view| view.id != chosen)
        );
        act(&mut game, action);
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(&mut game, Action::FinishSearch);
        }
        assert_eq!(game.object_view(chosen).zone, Zone::Hand);
    }
    drain(&mut game);

    let mut game = scenario(p);
    let dig = put(&mut game, p, "Dig Up the Body", Zone::Hand);
    let payer = put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
    let newest = put(&mut game, p, "Midnight Assassin", Zone::Library);
    act(&mut game, Action::AnnounceCast { card: dig });
    casualty(&mut game, payer, 1, None);
    find_action(&mut game, |action| {
        matches!(action, Action::SelectGraveyardReturn { .. })
    });
    assert_eq!(game.object_view(newest).zone, Zone::Graveyard);
    let object = game.object_ref(newest);
    act(&mut game, Action::SelectGraveyardReturn { object });
    if game
        .legal_actions()
        .contains(&Action::FinishGraveyardReturn)
    {
        act(&mut game, Action::FinishGraveyardReturn);
    }
    find_action(&mut game, |action| {
        matches!(action, Action::FinishGraveyardReturn)
    });
    act(&mut game, Action::FinishGraveyardReturn);
    drain(&mut game);
    assert_eq!(game.object_view(newest).zone, Zone::Hand);
    assert_eq!(game.state.players[p.index()].library.len(), 5);
}

#[test]
fn incriminate_and_rogues_gallery_require_their_group_constraints() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Incriminate", Zone::Hand);
    let first = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, p.other(), "Midnight Assassin", Zone::Battlefield);
    let third = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, target(first));
    reject(&mut game, target(third));
    act(&mut game, target(second));
    pay_if_pending(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(p.other()));
    let object = game.object_ref(second);
    act(&mut game, Action::Sacrifice { object });
    drain(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Battlefield);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);

    let mut game = scenario(p);
    let gallery = put(&mut game, p, "Rogues' Gallery", Zone::Hand);
    let multicolor = put(&mut game, p, "Balmor, Battlemage Captain", Zone::Graveyard);
    let red = put(&mut game, p, "Fear of Missing Out", Zone::Graveyard);
    let colorless = put(&mut game, p, "Gingerbrute", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: gallery });
    let slot = |card, color| Action::ChooseTargetColor {
        target: Target::Card(card),
        color,
    };
    act(&mut game, slot(multicolor, ChoiceColor::Blue));
    reject(&mut game, slot(colorless, ChoiceColor::Black));
    reject(&mut game, slot(red, ChoiceColor::Blue));
    act(&mut game, slot(red, ChoiceColor::Red));
    act(&mut game, Action::FinishTargets);
    pay_if_pending(&mut game);
    drain(&mut game);
    for recovered in [multicolor, red] {
        assert_eq!(game.object_view(recovered).zone, Zone::Hand);
    }
    assert_eq!(game.object_view(colorless).zone, Zone::Graveyard);
}

#[test]
fn deal_gone_bad_keeps_independent_targets_and_demonstrates_scry_draw_and_life_loss() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Deal Gone Bad", Zone::Hand);
    let victim = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    announce(
        &mut game,
        spell,
        &[Target::Card(victim), Target::Player(p.other())],
    );
    game.move_object(victim, Zone::Exile);
    drain(&mut game);
    assert_eq!(game.state.players[p.other().index()].library.len(), 5);

    let due = put(&mut game, p, "Demon's Due", Zone::Hand);
    let bottom = put(&mut game, p, "Strangle", Zone::Library);
    let top = put(&mut game, p, "Antagonize", Zone::Library);
    cast(&mut game, due, None);
    let action = Action::ArrangeLibrary {
        card: top,
        destination: LibraryDestination::Top,
    };
    find_action(&mut game, |candidate| *candidate == action);
    assert!(
        !game
            .observe(p.other())
            .objects
            .iter()
            .any(|object| object.id == top)
    );
    act(&mut game, action);
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: bottom,
            destination: LibraryDestination::Bottom,
        },
    );
    drain(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.object_view(bottom).zone, Zone::Library);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.state.players[p.index()].life, 18);
}

fn choose_clause(game: &mut Game, wanted: CastCostClause) {
    let clause = game
        .observe(game.actor().unwrap())
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| !row.paid && row.clause == wanted)
        .unwrap();
    act(
        game,
        Action::ChooseCastCost {
            clause: clause.try_into().unwrap(),
        },
    );
}

#[test]
fn dusk_mangler_pays_one_additional_cost_and_each_opponent_loses_creature_card_and_life() {
    let p = Player::P0;
    let mut game = scenario(p);
    let mangler = put(&mut game, p, "Dusk Mangler", Zone::Hand);
    let allied_creature = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let allied_hand = put(&mut game, p, "Forest", Zone::Hand);
    let rival_creature = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let rival_hand = put(&mut game, p.other(), "Strangle", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: mangler });
    act(&mut game, Action::BeginOrderedCosts);
    choose_clause(&mut game, CastCostClause::Mana);
    pay(&mut game);
    choose_clause(&mut game, CastCostClause::Additional);
    for route in [Some(allied_creature), Some(allied_hand), None] {
        let mut branch = game.clone();
        let action = route.map_or(Action::ChooseAdditionalLife, |card| {
            Action::ChooseAdditionalCost {
                object: branch.object_ref(card),
            }
        });
        act(&mut branch, action);
        let object = branch.object_ref(rival_creature);
        let sacrifice = Action::Sacrifice { object };
        find_action(&mut branch, |candidate| *candidate == sacrifice);
        assert_eq!(branch.actor(), Some(p.other()));
        act(&mut branch, sacrifice);
        discard(&mut branch, rival_hand);
        drain(&mut branch);
        assert_eq!(branch.object_view(rival_creature).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(rival_hand).zone, Zone::Graveyard);
        assert_eq!(branch.state.players[p.other().index()].life, 16);
        assert_eq!(
            branch.state.players[p.index()].life,
            if route.is_none() { 16 } else { 20 }
        );
        assert_eq!(branch.object_view(mangler).zone, Zone::Battlefield);
        if let Some(card) = route {
            assert_eq!(branch.object_view(card).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn extract_the_truth_modes_choose_only_printed_cards_and_require_an_enchantment_sacrifice() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Extract the Truth", Zone::Hand);
    let creature = put(&mut game, p.other(), "Bear Cub", Zone::Hand);
    let untouchable = put(&mut game, p.other(), "Forest", Zone::Hand);
    let enchantment = put(&mut game, p.other(), "Impact Tremors", Zone::Battlefield);
    let rival_creature = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let mut revealed = game.clone();
    play_mode(&mut revealed, spell, 0, Target::Player(p.other()));
    find_action(&mut revealed, |action| {
        matches!(action, Action::ChooseHandCard { .. })
    });
    assert!(
        revealed
            .observe(p)
            .objects
            .iter()
            .any(|object| object.id == untouchable)
    );
    let object = revealed.object_ref(untouchable);
    reject(
        &mut revealed,
        Action::ChooseHandCard {
            object: Some(object),
        },
    );
    let object = revealed.object_ref(creature);
    act(
        &mut revealed,
        Action::ChooseHandCard {
            object: Some(object),
        },
    );
    drain(&mut revealed);
    assert_eq!(revealed.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(revealed.object_view(untouchable).zone, Zone::Hand);

    play_mode(&mut game, spell, 1, Target::Player(p.other()));
    let object = game.object_ref(enchantment);
    let sacrifice = Action::Sacrifice { object };
    find_action(&mut game, |action| *action == sacrifice);
    let object = game.object_ref(rival_creature);
    reject(&mut game, Action::Sacrifice { object });
    act(&mut game, sacrifice);
    drain(&mut game);
    assert_eq!(game.object_view(enchantment).zone, Zone::Graveyard);
}

#[test]
fn cutthroat_tavern_and_scrivener_track_life_costs_in_the_correct_turns() {
    let p = Player::P0;
    let mut game = scenario(p);
    let contender = put(&mut game, p, "Cutthroat Contender", Zone::Battlefield);
    let swindler = put(&mut game, p, "Tavern Swindler", Zone::Battlefield);
    let scrivener = put(&mut game, p, "Vampire Scrivener", Zone::Battlefield);
    assert!(game.keywords(scrivener).contains(Keywords::FLYING));
    act(&mut game, activate(contender, 0));
    pay_if_pending(&mut game);
    drain(&mut game);
    reject(&mut game, activate(contender, 0));
    assert_eq!(stats(&game, contender), (2, 1));
    assert_eq!(game.counter_count(scrivener, CounterKind::PlusOne), 1);

    for seed in [7, 9] {
        let mut branch = game.clone();
        branch.state.rng = Rng(seed);
        let mut expected_rng = branch.state.rng;
        let won = expected_rng.below(2) == 1;
        act(&mut branch, activate(swindler, 0));
        pay_if_pending(&mut branch);
        assert!(branch.object_view(swindler).tapped);
        assert_eq!(branch.state.players[p.index()].life, 16);
        drain(&mut branch);
        assert_eq!(branch.state.rng, expected_rng);
        assert_eq!(
            branch.state.players[p.index()].life,
            if won { 22 } else { 16 }
        );
        assert_eq!(
            branch.counter_count(scrivener, CounterKind::PlusOne),
            if won { 3 } else { 2 }
        );
    }
    game.finish_cleanup();
    game.state.active = p.other();
    game.state.priority = p;
    act(&mut game, activate(contender, 0));
    pay_if_pending(&mut game);
    drain(&mut game);
    game.gain_life(p, 1);
    drain(&mut game);
    assert_eq!(game.counter_count(scrivener, CounterKind::PlusOne), 1);
}

#[test]
fn the_readied_cost_reductions_respect_life_total_and_effective_target_color() {
    let p = Player::P0;
    let mut game = scenario(p);
    let shadow = put(&mut game, p, "Shadow of Mortality", Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 2, 0, 0, 0];
    game.state.players[p.index()].life = 8;
    reject(&mut game, Action::AnnounceCast { card: shadow });
    game.state.players[p.index()].life = 7;
    cast(&mut game, shadow, None);
    drain(&mut game);
    assert_eq!(stats(&game, shadow), (7, 7));
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);

    let mut game = scenario(p);
    let whack = put(&mut game, p, "Whack", Zone::Hand);
    let white = put(&mut game, p.other(), "Healer's Hawk", Zone::Battlefield);
    let black = put(&mut game, p.other(), "Midnight Assassin", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
    act(&mut game, Action::AnnounceCast { card: whack });
    reject(&mut game, target(black));
    act(&mut game, target(white));
    pay_if_pending(&mut game);
    drain(&mut game);
    assert_eq!(game.object_view(white).zone, Zone::Graveyard);
    assert_eq!(game.object_view(black).zone, Zone::Battlefield);

    let mut game = scenario(p);
    let spell = put(&mut game, p, "Torch Breath", Zone::Hand);
    let blue = put(&mut game, p.other(), "Mockingbird", Zone::Battlefield);
    let nonblue = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let counter = put(&mut game, p.other(), "Cancel", Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    reject(&mut game, target(nonblue));
    act(&mut game, target(blue));
    pay_if_pending(&mut game);
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(spell)));
    drain(&mut game);
    assert_eq!(game.object_view(blue).zone, Zone::Graveyard);
    assert_eq!(game.object_view(nonblue).zone, Zone::Battlefield);
}

#[test]
fn both_hybrid_activations_commit_the_real_zone_and_mana_cost() {
    let p = Player::P0;
    for red in [false, true] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Maestros Initiate", Zone::Graveyard);
        let chosen = put(&mut game, p, "Strangle", Zone::Hand);
        game.state.players[p.index()].mana = if red {
            [0, 0, 0, 1, 0, 4]
        } else {
            [0, 1, 0, 0, 0, 4]
        };
        act(&mut game, activate(source, 0));
        if matches!(game.state.pending, Pending::ActivationCost { .. }) {
            act(
                &mut game,
                Action::ChooseActivationCost {
                    cost: u16::from(red),
                },
            );
        }
        pay_if_pending(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Exile);
        discard(&mut game, chosen);
        drain(&mut game);
        assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
        assert_eq!(game.object_view(chosen).zone, Zone::Graveyard);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    }

    for green in [false, true] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Riveteers Initiate", Zone::Battlefield);
        game.state.players[p.index()].mana = if green {
            [0, 0, 0, 0, 1, 1]
        } else {
            [0, 0, 1, 0, 0, 1]
        };
        act(&mut game, activate(source, 0));
        if matches!(game.state.pending, Pending::ActivationCost { .. }) {
            act(
                &mut game,
                Action::ChooseActivationCost {
                    cost: u16::from(green),
                },
            );
        }
        pay_if_pending(&mut game);
        drain(&mut game);
        assert!(game.keywords(source).contains(Keywords::DEATHTOUCH));
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        game.finish_cleanup();
        assert!(!game.keywords(source).contains(Keywords::DEATHTOUCH));
    }
}

#[test]
fn sanguine_spy_surveillance_and_paid_draw_recheck_the_graveyard() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Sanguine Spy", Zone::Battlefield);
    let sacrifice = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let top = put(&mut game, p, "Demon's Due", Zone::Library);
    assert!(
        game.keywords(source)
            .contains(Keywords::MENACE.union(Keywords::LIFELINK))
    );
    act(&mut game, activate(source, 0));
    pay_if_pending(&mut game);
    let object = game.object_ref(source);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    let object = game.object_ref(sacrifice);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay_if_pending(&mut game);
    let surveil = Action::ArrangeLibrary {
        card: top,
        destination: LibraryDestination::Graveyard,
    };
    find_action(&mut game, |action| *action == surveil);
    act(&mut game, surveil);
    drain(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Graveyard);
    for name in ["Forest", "Strangle", "Midnight Assassin"] {
        put(&mut game, p, name, Zone::Graveyard);
    }
    game.begin_step(Step::End);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    let mut below_threshold = game.clone();
    below_threshold.move_object(top, Zone::Exile);
    drain(&mut below_threshold);
    assert_eq!(
        below_threshold.state.players[p.index()].cards_drawn_this_turn,
        0
    );
    find_action(&mut game, |a| *a == Action::PayResolutionLife);
    act(&mut game, Action::PayResolutionLife);
    drain(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[p.index()].life, 18);
}

fn choose_blitz(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::AnnounceBlitz { object });
    if game.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(game, Action::BeginOrderedCosts);
        choose_clause(game, CastCostClause::Life(2));
        choose_clause(game, CastCostClause::Mana);
    }
    pay_if_pending(game);
}

#[test]
fn each_printed_blitz_cost_grants_haste_and_death_draw_and_native_triggers_still_resolve() {
    let p = Player::P0;
    let rows = [
        ("Girder Goons", [0, 0, 1, 0, 0, 3]),
        ("Night Clubber", [0, 0, 1, 0, 0, 2]),
        ("Tenacious Underdog", [0, 0, 2, 0, 0, 2]),
        ("Jaxis, the Troublemaker", [0, 0, 0, 1, 0, 1]),
        ("Mayhem Patrol", [0, 0, 0, 1, 0, 1]),
        ("Plasma Jockey", [0, 0, 0, 1, 0, 2]),
        ("Pugnacious Pugilist", [0, 0, 0, 1, 0, 3]),
        ("Riveteers Requisitioner", [0, 0, 0, 1, 0, 2]),
    ];
    for (name, payment) in rows {
        let mut game = scenario(p);
        let card = put(&mut game, p, name, Zone::Hand);
        let rival = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
        let ally = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let mut ordinary = game.clone();
        cast(&mut ordinary, card, None);
        drain(&mut ordinary);
        assert!(!ordinary.keywords(card).contains(Keywords::HASTE), "{name}");

        game.state.players[p.index()].mana = payment;
        choose_blitz(&mut game, card);
        drain(&mut game);
        assert!(game.keywords(card).contains(Keywords::HASTE), "{name}");
        assert_eq!(game.state.players[p.index()].mana, [0; 6], "{name}");
        assert_eq!(
            game.state.players[p.index()].life,
            if name == "Tenacious Underdog" { 18 } else { 20 },
            "{name}"
        );
        assert_eq!(
            stats(&game, rival),
            if name == "Night Clubber" {
                (1, 1)
            } else {
                (2, 2)
            },
            "{name}"
        );
        assert_eq!(stats(&game, ally), (2, 2), "{name}");

        game.begin_step(Step::End);
        drain(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Graveyard, "{name}");
        assert_eq!(
            game.state.players[p.index()].cards_drawn_this_turn,
            1,
            "{name}"
        );
        if name == "Girder Goons" {
            let rogues = tokens(&game, p, "Rogue");
            assert_eq!(rogues.len(), 1);
            assert!(game.object_view(rogues[0]).tapped);
            assert_eq!(stats(&game, rogues[0]), (2, 2));
        }
        if name == "Riveteers Requisitioner" {
            assert_eq!(tokens(&game, p, "Treasure").len(), 1);
        }
        if name == "Tenacious Underdog" {
            game.state.step = Step::Main2;
            game.state.players[p.index()].mana = payment;
            reject(&mut game, Action::AnnounceCast { card });
            choose_blitz(&mut game, card);
            drain(&mut game);
            assert_eq!(game.object_view(card).zone, Zone::Battlefield);
            assert_eq!(game.state.players[p.index()].life, 16);
        }
    }
}

fn attack(game: &mut Game, source: CardId) {
    game.begin_step(Step::Attackers);
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: source });
    act(game, Action::FinishAttackers);
}

#[test]
fn each_attack_trigger_changes_the_correct_target_or_combat_membership() {
    let p = Player::P0;
    let mut game = scenario(p);
    let heavy = put(&mut game, p, "Shakedown Heavy", Zone::Battlefield);
    assert!(game.keywords(heavy).contains(Keywords::MENACE));
    attack(&mut game, heavy);
    let mut decline = game.clone();
    choose_optional(&mut decline, false);
    assert_eq!(decline.state.attackers[0].card, heavy);
    choose_optional(&mut game, true);
    assert!(game.state.attackers.is_empty());
    assert!(!game.object_view(heavy).tapped);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);

    let mut game = scenario(p);
    let patrol = put(&mut game, p, "Mayhem Patrol", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    attack(&mut game, patrol);
    find_action(&mut game, |action| *action == target(enemy));
    act(&mut game, target(enemy));
    drain(&mut game);
    assert_eq!(stats(&game, enemy), (3, 2));
    assert!(game.keywords(patrol).contains(Keywords::MENACE));

    let mut game = scenario(p);
    let jockey = put(&mut game, p, "Plasma Jockey", Zone::Battlefield);
    let allied = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    attack(&mut game, jockey);
    find_action(&mut game, |action| *action == target(rival));
    reject(&mut game, target(allied));
    act(&mut game, target(rival));
    drain(&mut game);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: rival,
            attacker: jockey,
        },
    );
}

#[test]
fn pugilist_creates_a_selected_attacking_devil_that_deals_damage_when_it_dies() {
    let p = Player::P0;
    let mut game = scenario(p);
    let pugilist = put(&mut game, p, "Pugnacious Pugilist", Zone::Battlefield);
    let walker = put(
        &mut game,
        p.other(),
        "Liliana of the Veil",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 3);
    attack(&mut game, pugilist);
    let defender = CombatDefender::Planeswalker(game.object_ref(walker));
    let action = Action::ChooseMobilizeDefender { defender };
    find_action(&mut game, |candidate| *candidate == action);
    act(&mut game, action);
    let devils = tokens(&game, p, "Devil");
    assert_eq!(devils.len(), 1);
    let devil = devils[0];
    assert_eq!(stats(&game, devil), (1, 1));
    assert!(game.object_view(devil).tapped);
    assert!(
        game.state
            .attackers
            .iter()
            .any(|attacker| { attacker.card == devil && attacker.defender == Some(defender) })
    );
    game.move_object(devil, Zone::Graveyard);
    let action = Action::ChooseTarget {
        target: Target::Player(p.other()),
    };
    find_action(&mut game, |candidate| *candidate == action);
    act(&mut game, action);
    drain(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 19);
}

#[test]
fn jaxis_only_copies_another_controlled_creature_and_gives_an_independent_delayed_death_draw() {
    let p = Player::P0;
    let mut game = scenario(p);
    let jaxis = put(&mut game, p, "Jaxis, the Troublemaker", Zone::Battlefield);
    let discardable = put(&mut game, p, "Strangle", Zone::Hand);
    let ally = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    game.state.step = Step::Upkeep;
    reject(&mut game, activate(jaxis, 0));
    game.state.step = Step::Main1;
    act(&mut game, activate(jaxis, 0));
    reject(&mut game, target(rival));
    reject(&mut game, target(jaxis));
    act(&mut game, target(ally));
    pay_if_pending(&mut game);
    let object = game.object_ref(discardable);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay_if_pending(&mut game);
    drain(&mut game);
    let copies = tokens(&game, p, "Bear");
    assert_eq!(copies.len(), 1);
    let copy = copies[0];
    assert_eq!(stats(&game, copy), (2, 2));
    assert!(game.keywords(copy).contains(Keywords::HASTE));
    assert!(game.object_view(jaxis).tapped);
    assert_eq!(game.object_view(discardable).zone, Zone::Graveyard);
    game.move_object(jaxis, Zone::Graveyard);
    game.begin_step(Step::End);
    drain(&mut game);
    assert!(!game.on_battlefield(copy));
    assert!(game.on_battlefield(ally));
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
}

#[test]
fn big_score_pays_a_discard_and_exhibition_magician_offers_its_two_distinct_tokens() {
    let p = Player::P0;
    let mut game = scenario(p);
    let score = put(&mut game, p, "Big Score", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: score });
    let discardable = put(&mut game, p, "Forest", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: score });
    let object = game.object_ref(discardable);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay_if_pending(&mut game);
    drain(&mut game);
    assert_eq!(game.object_view(discardable).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(tokens(&game, p, "Treasure").len(), 2);

    for mode in 0..2 {
        let mut game = scenario(p);
        let magician = put(&mut game, p, "Exhibition Magician", Zone::Hand);
        cast(&mut game, magician, None);
        let action = Action::ChooseMode { mode };
        find_action(&mut game, |candidate| *candidate == action);
        act(&mut game, action);
        drain(&mut game);
        assert_eq!(tokens(&game, p, "Citizen").len(), usize::from(mode == 0));
        assert_eq!(tokens(&game, p, "Treasure").len(), usize::from(mode == 1));
    }
}

#[test]
fn devilish_valet_doubles_current_power_once_for_each_new_controlled_creature() {
    let p = Player::P0;
    let mut game = scenario(p);
    let valet = put(&mut game, p, "Devilish Valet", Zone::Battlefield);
    assert!(
        game.keywords(valet)
            .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
    );
    let boost = put(&mut game, p, "Antagonize", Zone::Hand);
    cast(&mut game, boost, Some(Target::Card(valet)));
    drain(&mut game);
    assert_eq!(stats(&game, valet), (5, 6));
    let join = put(&mut game, p, "Join the Maestros", Zone::Hand);
    let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: join });
    casualty(&mut game, bear, 2, None);
    drain(&mut game);
    assert_eq!(stats(&game, valet), (20, 6));
    game.finish_cleanup();
    assert_eq!(stats(&game, valet), (1, 3));
}

#[test]
fn stockpile_and_goldhound_use_real_tap_and_sacrifice_mana_abilities() {
    let p = Player::P0;
    let mut game = scenario(p);
    let stockpile = put(&mut game, p, "Glittering Stockpile", Zone::Battlefield);
    let goldhound = put(&mut game, p, "Goldhound", Zone::Hand);
    let produce = |card, ability, production| Action::ActivateMana {
        card,
        ability,
        production,
        payment: [0; 6],
        counter_payment: Counters::default(),
    };
    cast(&mut game, goldhound, None);
    drain(&mut game);
    assert!(
        game.keywords(goldhound)
            .contains(Keywords::MENACE.union(Keywords::FIRST_STRIKE))
    );
    assert!(game.has_subtype(goldhound, "Treasure"));
    reject(&mut game, produce(goldhound, 0, [0; 6]));
    let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let boost = put(&mut game, p, "Daring Escape", Zone::Hand);
    cast(&mut game, boost, Some(Target::Card(bear)));
    let top = *game.state.players[p.index()].library.last().unwrap();
    let keep = Action::ArrangeLibrary {
        card: top,
        destination: LibraryDestination::Top,
    };
    find_action(&mut game, |candidate| *candidate == keep);
    act(&mut game, keep);
    drain(&mut game);
    assert_eq!(stats(&game, bear), (3, 2));
    assert!(game.keywords(bear).contains(Keywords::FIRST_STRIKE));
    game.state.objects[goldhound as usize].summoning_sick = false;
    act(&mut game, produce(goldhound, 0, [0, 0, 0, 0, 1, 0]));
    assert_eq!(game.object_view(goldhound).zone, Zone::Graveyard);

    act(&mut game, produce(stockpile, 0, [0, 0, 0, 1, 0, 0]));
    assert_eq!(game.counter_count(stockpile, CounterKind::Stash), 1);
    game.add_counter(stockpile, CounterKind::Stash, 2);
    game.untap_objects(&[stockpile], untap_rules::UntapCause::Effect);
    game.clear_step_mana(false, false);
    act(&mut game, produce(stockpile, 1, [0; 6]));
    reject(
        &mut game,
        Action::ChooseMana {
            production: [0, 1, 2, 0, 0, 0],
        },
    );
    act(
        &mut game,
        Action::ChooseMana {
            production: [0, 3, 0, 0, 0, 0],
        },
    );
    assert_eq!(game.object_view(stockpile).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].mana, [0, 3, 0, 0, 0, 0]);
}

#[test]
fn hoard_hauler_crews_then_counts_the_players_current_artifacts_at_resolution() {
    let p = Player::P0;
    let mut game = scenario(p);
    let vehicle = put(&mut game, p, "Hoard Hauler", Zone::Battlefield);
    let crewer = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let old_artifact = put(&mut game, p.other(), "Candy Trail", Zone::Battlefield);
    put(&mut game, p, "Candy Trail", Zone::Battlefield);
    act(&mut game, activate(vehicle, 0));
    let object = game.object_ref(crewer);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    drain(&mut game);
    assert!(game.object_view(crewer).tapped);
    assert_eq!(stats(&game, vehicle), (5, 5));
    assert!(game.keywords(vehicle).contains(Keywords::TRAMPLE));
    attack(&mut game, vehicle);
    find_action(&mut game, |candidate| {
        matches!(candidate, Action::FinishBlockers)
    });
    act(&mut game, Action::FinishBlockers);
    for _ in 0..8 {
        if game.state.players[p.other().index()].life == 15 {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.players[p.other().index()].life, 15);
    game.move_object(old_artifact, Zone::Graveyard);
    put(&mut game, p.other(), "Candy Trail", Zone::Battlefield);
    put(&mut game, p.other(), "Candy Trail", Zone::Battlefield);
    drain(&mut game);
    assert_eq!(tokens(&game, p, "Treasure").len(), 2);
}

fn paid_sacrifice(game: &mut Game, card: CardId, ability: u16, payment: CardId) {
    act(game, activate(card, ability));
    pay_if_pending(game);
    let object = game.object_ref(payment);
    act(game, Action::ChooseAdditionalCost { object });
    pay_if_pending(game);
}

#[test]
fn face_breaker_creates_one_treasure_per_damage_step_and_arsonist_reads_actual_sacrifices() {
    let p = Player::P0;
    let mut game = scenario(p);
    let breaker = put(&mut game, p, "Professional Face-Breaker", Zone::Battlefield);
    let hound = put(&mut game, p, "Goldhound", Zone::Battlefield);
    let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    assert!(game.keywords(breaker).contains(Keywords::MENACE));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in [breaker, hound, bear] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    find_action(&mut game, |action| matches!(action, Action::FinishBlockers));
    act(&mut game, Action::FinishBlockers);
    for _ in 0..20 {
        if tokens(&game, p, "Treasure").len() == 2 {
            break;
        }
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. } | Action::Pass)
        });
    }
    assert_eq!(game.state.players[p.other().index()].life, 15);
    let treasure = tokens(&game, p, "Treasure");
    assert_eq!(treasure.len(), 2);
    let existing_land = put(&mut game, p, "Forest", Zone::Library);
    paid_sacrifice(&mut game, breaker, 0, treasure[0]);
    drain(&mut game);
    assert_eq!(game.object_view(existing_land).zone, Zone::Exile);
    assert_eq!(
        game.observe(p).exile_permissions[0].object,
        game.object_ref(existing_land)
    );
    paid_sacrifice(&mut game, breaker, 0, treasure[1]);
    drain(&mut game);
    let arsonist = put(&mut game, p, "Pyre-Sledge Arsonist", Zone::Battlefield);
    let bystander = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    game.move_object(bystander, Zone::Graveyard);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut game, activate(arsonist, 0));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    pay_if_pending(&mut game);
    drain(&mut game);
    assert!(game.object_view(arsonist).tapped);
    assert_eq!(game.state.players[p.other().index()].life, 13);
    game.finish_cleanup();
    assert!(game.observe(p).exile_permissions.is_empty());
}

#[test]
fn sticky_fingers_and_jackhammer_apply_to_the_actual_attached_creature() {
    let p = Player::P0;
    let mut game = scenario(p);
    let hammer = put(&mut game, p, "Jackhammer", Zone::Battlefield);
    let carrier = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    act(&mut game, activate(hammer, 0));
    reject(&mut game, target(rival));
    act(&mut game, target(carrier));
    pay_if_pending(&mut game);
    drain(&mut game);
    assert_eq!(stats(&game, carrier), (4, 2));
    game.move_object(hammer, Zone::Graveyard);
    assert_eq!(stats(&game, carrier), (2, 2));

    let aura = put(&mut game, p, "Sticky Fingers", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(rival)));
    drain(&mut game);
    assert!(game.keywords(rival).contains(Keywords::MENACE));
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(rival),
        target: Target::Player(p),
        amount: 2,
        combat: true,
        preventable: true,
    }]);
    game.advance_replacements(false);
    drain(&mut game);
    assert_eq!(tokens(&game, p.other(), "Treasure").len(), 1);
    assert!(tokens(&game, p, "Treasure").is_empty());
    game.move_object(rival, Zone::Graveyard);
    drain(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(
        game.state.players[p.other().index()].cards_drawn_this_turn,
        0
    );
}

#[test]
fn sizzling_soloists_second_resolution_alone_marks_the_next_combat_attacker() {
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Sizzling Soloist", Zone::Battlefield);
    let first = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    for recipient in [first, second] {
        let newcomer = put(&mut game, p, "Crooked Custodian", Zone::Hand);
        cast(&mut game, newcomer, None);
        find_action(&mut game, |action| *action == target(recipient));
        act(&mut game, target(recipient));
        drain(&mut game);
        if recipient == first {
            assert!(game.observe(p).must_attack_next_combat.is_empty());
        }
    }
    assert_eq!(
        game.observe(p).must_attack_next_combat,
        [game.object_ref(second)]
    );
}

#[test]
fn red_damage_spells_keep_their_modes_targets_and_artifact_death_tally() {
    let p = Player::P0;
    let mut base = scenario(p);
    let ready = put(&mut base, p, "Ready to Rumble", Zone::Hand);
    let artifact = put(&mut base, p.other(), "Candy Trail", Zone::Battlefield);
    let creature = put(&mut base, p.other(), "Hill Giant", Zone::Battlefield);
    let mut deal_five = base.clone();
    play_mode(&mut deal_five, ready, 0, Target::Card(creature));
    drain(&mut deal_five);
    assert_eq!(deal_five.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(deal_five.object_view(artifact).zone, Zone::Battlefield);
    let mut destroy = base.clone();
    play_mode(&mut destroy, ready, 1, Target::Card(artifact));
    drain(&mut destroy);
    assert_eq!(destroy.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(destroy.object_view(artifact).zone, Zone::Graveyard);

    let strangle = put(&mut base, p, "Strangle", Zone::Hand);
    act(&mut base, Action::AnnounceCast { card: strangle });
    reject(&mut base, target(artifact));
    reject(
        &mut base,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    act(&mut base, target(creature));
    pay_if_pending(&mut base);
    drain(&mut base);
    assert_eq!(base.object_view(creature).zone, Zone::Graveyard);

    let mut game = scenario(p);
    let assault = put(&mut game, p, "Structural Assault", Zone::Hand);
    let earlier = put(&mut game, p, "Candy Trail", Zone::Battlefield);
    game.move_object(earlier, Zone::Graveyard);
    let destroyed = put(&mut game, p.other(), "Candy Trail", Zone::Battlefield);
    let shielded = put(&mut game, p.other(), "Candy Trail", Zone::Battlefield);
    game.add_counter(shielded, CounterKind::Shield, 1);
    let victim = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let survivor = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    cast(&mut game, assault, None);
    drain(&mut game);
    assert_eq!(game.object_view(destroyed).zone, Zone::Graveyard);
    assert_eq!(game.object_view(shielded).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(shielded, CounterKind::Shield), 0);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(survivor).damage, 2);
}

fn establish_hideaway(game: &mut Game, enchantment: CardId, hidden: CardId) {
    cast(game, enchantment, None);
    let select = Action::SelectLibrary { card: hidden };
    find_action(game, |action| *action == select);
    reject(game, Action::FinishLibrarySelection);
    act(game, select);
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(game, Action::FinishLibrarySelection);
    }
    drain(game);
}

fn cast_hidden(game: &mut Game, card: CardId) {
    let action = Action::CastExiledDuringResolution {
        object: game.object_ref(card),
        face: CastFace::Normal,
    };
    find_action(game, |candidate| *candidate == action);
    act(game, action);
    pay_if_pending(game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(game, Action::FinishResolutionCasts);
    }
    drain(game);
}

#[test]
fn cemetery_tampering_checks_the_threshold_after_the_optional_mill() {
    let p = Player::P0;
    let mut game = scenario(p);
    let cemetery = put(&mut game, p, "Cemetery Tampering", Zone::Hand);
    let hidden = put(&mut game, p, "Crooked Custodian", Zone::Library);
    establish_hideaway(&mut game, cemetery, hidden);
    assert_eq!(game.object_view(hidden).zone, Zone::Exile);
    assert!(game.can_view_hideaway(p, game.object_ref(hidden)));
    assert!(!game.can_view_hideaway(p.other(), game.object_ref(hidden)));
    for _ in 0..19 {
        put(&mut game, p, "Forest", Zone::Graveyard);
    }
    game.begin_step(Step::Upkeep);
    let mut below = game.clone();
    choose_optional(&mut below, false);
    drain(&mut below);
    assert_eq!(below.object_view(hidden).zone, Zone::Exile);
    choose_optional(&mut game, true);
    cast_hidden(&mut game, hidden);
    assert_eq!(game.object_view(hidden).zone, Zone::Battlefield);
    assert!(game.object_view(hidden).tapped);
}

#[test]
fn widespread_thieving_can_spend_the_treasure_just_created_for_its_linked_hideaway() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Widespread Thieving", Zone::Hand);
    let hidden = put(&mut game, p, "Bear Cub", Zone::Library);
    establish_hideaway(&mut game, source, hidden);
    let monocolor = put(&mut game, p, "Goldhound", Zone::Hand);
    cast(&mut game, monocolor, None);
    drain(&mut game);
    assert!(tokens(&game, p, "Treasure").is_empty());
    let multicolor = put(&mut game, p, "Balmor, Battlemage Captain", Zone::Hand);
    cast(&mut game, multicolor, None);
    game.state.players[p.index()].mana = [1, 1, 1, 0, 1, 0];
    find_action(&mut game, |action| {
        matches!(action, Action::DeclineResolutionMana)
    });
    let treasure = tokens(&game, p, "Treasure")[0];
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    drain(&mut decline);
    assert_eq!(decline.object_view(hidden).zone, Zone::Exile);
    assert!(decline.on_battlefield(treasure));

    act(
        &mut game,
        Action::ActivateMana {
            card: treasure,
            ability: 0,
            production: [0, 0, 0, 1, 0, 0],
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    cast_hidden(&mut game, hidden);
    assert_eq!(game.object_view(hidden).zone, Zone::Battlefield);
    assert!(!game.on_battlefield(treasure));
}

#[test]
fn arcane_bombardment_casts_an_exact_linked_copy_and_only_triggers_on_the_first_cast() {
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Arcane Bombardment", Zone::Battlefield);
    let draw = put(&mut game, p, "Divination", Zone::Graveyard);
    let land = put(&mut game, p, "Forest", Zone::Graveyard);
    let first = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, first, Some(Target::Player(p.other())));
    find_action(&mut game, |action| {
        matches!(action, Action::CastExiledDuringResolution { .. })
    });
    assert_eq!(game.object_view(draw).zone, Zone::Exile);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    let copy = game.state.resolution_free_casts.as_ref().unwrap().remaining[0];
    assert_ne!(copy, game.object_ref(draw));
    assert_eq!(
        game.object_view(copy.card).card,
        game.object_view(draw).card
    );
    cast_hidden(&mut game, copy.card);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.state.players[p.other().index()].life, 18);

    let second = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, second, Some(Target::Player(p.other())));
    drain(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.other().index()].life, 16);
}

#[test]
fn rob_the_archives_and_unlucky_witness_grant_their_distinct_exile_permissions() {
    let p = Player::P0;
    let mut game = scenario(p);
    let archive = put(&mut game, p, "Rob the Archives", Zone::Hand);
    let payer = put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: archive });
    casualty(&mut game, payer, 1, None);
    drain(&mut game);
    assert_eq!(game.observe(p).exile_permissions.len(), 4);
    let land = game.observe(p).exile_permissions[0].object.card;
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    game.finish_cleanup();
    assert!(game.observe(p).exile_permissions.is_empty());

    let mut game = scenario(p);
    let witness = put(&mut game, p, "Unlucky Witness", Zone::Battlefield);
    let land = put(&mut game, p, "Forest", Zone::Library);
    let creature = put(&mut game, p, "Bear Cub", Zone::Library);
    let kill = put(&mut game, p, "Murder", Zone::Hand);
    cast(&mut game, kill, Some(Target::Card(witness)));
    drain(&mut game);
    let grant = game.observe(p).paid_exile_allowances[0].clone();
    assert_eq!(grant.expiry, ExilePlayExpiry::StartOfNextEndStep(p));
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    assert_eq!(game.object_view(creature).zone, Zone::Exile);
    let spell = Action::AnnounceExileAllowance {
        object: game.object_ref(creature),
        allowance: grant.id,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    assert!(game.legal_actions().contains(&spell));
    let mut plays_land = game.clone();
    let object = plays_land.object_ref(land);
    act(
        &mut plays_land,
        Action::PlayExileAllowanceLand {
            object,
            allowance: grant.id,
        },
    );
    reject(&mut plays_land, spell);
    assert_eq!(plays_land.object_view(land).zone, Zone::Battlefield);
    game.begin_step(Step::End);
    assert!(game.observe(p).paid_exile_allowances.is_empty());
}

#[test]
fn urabrask_exiles_on_own_upkeep_and_replaces_only_one_opposing_draw() {
    let p = Player::P0;
    let mut game = scenario(p);
    let urabrask = put(&mut game, p, "Urabrask, Heretic Praetor", Zone::Battlefield);
    let own = put(&mut game, p, "Forest", Zone::Library);
    let opponent_draw = put(&mut game, p.other(), "Bear Cub", Zone::Library);
    let opponent_exile = put(&mut game, p.other(), "Forest", Zone::Library);
    assert!(game.keywords(urabrask).contains(Keywords::HASTE));
    game.begin_step(Step::Upkeep);
    drain(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Exile);
    assert_eq!(
        game.observe(p).exile_permissions[0].object,
        game.object_ref(own)
    );
    game.finish_cleanup();
    assert_eq!(game.state.active, p.other());
    assert_eq!(game.state.step, Step::Upkeep);
    drain(&mut game);
    game.move_object(urabrask, Zone::Graveyard);
    game.draw_many_interruptible(p.other(), 2);
    drain(&mut game);
    assert_eq!(game.object_view(opponent_exile).zone, Zone::Exile);
    assert_eq!(game.object_view(opponent_draw).zone, Zone::Hand);
    assert_eq!(
        game.state.players[p.other().index()].cards_drawn_this_turn,
        1
    );
    assert_eq!(
        game.observe(p.other()).exile_permissions[0].object,
        game.object_ref(opponent_exile)
    );
}

#[test]
fn reprints_preserve_their_snc_rules_and_exact_controller_or_owner() {
    let p = Player::P0;
    let mut game = scenario(p);
    let official = put(&mut game, p, "Corrupt Court Official", Zone::Hand);
    let opponent_card = put(&mut game, p.other(), "Forest", Zone::Hand);
    cast(&mut game, official, None);
    let opponent = Action::ChooseTarget {
        target: Target::Player(p.other()),
    };
    find_action(&mut game, |action| *action == opponent);
    act(&mut game, opponent);
    discard(&mut game, opponent_card);
    drain(&mut game);
    assert_eq!(game.object_view(opponent_card).zone, Zone::Graveyard);

    let witness = put(&mut game, p, "Witness Protection", Zone::Hand);
    let hauler = put(&mut game, p.other(), "Hoard Hauler", Zone::Battlefield);
    let protected = put(&mut game, p.other(), "Midnight Assassin", Zone::Battlefield);
    game.add_counter(protected, CounterKind::PlusOne, 1);
    act(&mut game, Action::AnnounceCast { card: witness });
    reject(&mut game, target(hauler));
    act(&mut game, target(protected));
    pay_if_pending(&mut game);
    drain(&mut game);
    assert!(game.has_subtype(protected, "Citizen"));
    assert_eq!(game.keywords(protected), Keywords::NONE);
    assert_eq!(stats(&game, protected), (2, 2));
    game.move_object(witness, Zone::Graveyard);
    assert_eq!(stats(&game, protected), (2, 3));
    assert!(
        game.keywords(protected)
            .contains(Keywords::FLYING.union(Keywords::DEATHTOUCH))
    );

    let employment = put(&mut game, p, "Involuntary Employment", Zone::Hand);
    game.state.objects[protected as usize].tapped = true;
    cast(&mut game, employment, Some(Target::Card(protected)));
    drain(&mut game);
    assert_eq!(game.object_view(protected).controller, p);
    assert!(!game.object_view(protected).tapped);
    assert!(game.keywords(protected).contains(Keywords::HASTE));
    assert_eq!(tokens(&game, p, "Treasure").len(), 1);

    let fake = put(&mut game, p, "Fake Your Own Death", Zone::Hand);
    cast(&mut game, fake, Some(Target::Card(protected)));
    drain(&mut game);
    assert_eq!(stats(&game, protected), (4, 3));
    let kill = put(&mut game, p, "Murder", Zone::Hand);
    let before = game.object_ref(protected);
    cast(&mut game, kill, Some(Target::Card(protected)));
    drain(&mut game);
    assert_ne!(game.object_ref(protected), before);
    assert_eq!(game.object_view(protected).controller, p.other());
    assert!(game.object_view(protected).tapped);
    assert_eq!(tokens(&game, p, "Treasure").len(), 2);
    assert!(tokens(&game, p.other(), "Treasure").is_empty());
}
