use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const PLAYER: Player = Player::P0;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn split(card: CardId, half: SplitHalf) -> Action {
    Action::AnnounceSplit {
        card,
        half,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

fn activate(game: &mut Game, source: CardId, ability: usize, targets: &[Target]) {
    let action = game
        .legal_actions()
        .into_iter()
        .find(|action| match *action {
            Action::Activate {
                card,
                ability: slot,
                target,
                ..
            } => card == source && slot as usize == ability && target.as_slice() == targets,
            Action::AnnounceActivate {
                card,
                ability: slot,
                ..
            } => card == source && slot as usize == ability,
            _ => false,
        })
        .expect("source has the named activated ability");
    let announced = matches!(action, Action::AnnounceActivate { .. });
    act(game, action);
    if announced {
        for &target in targets {
            act(game, Action::ChooseTarget { target });
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(game, Action::FinishTargets);
        }
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(game);
        }
    }
}

fn put_trigger_or_pass(game: &mut Game) {
    if let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::PutTrigger { .. }))
    {
        act(game, action);
    } else {
        act(game, Action::Pass);
    }
}

fn pass_to_attackers(game: &mut Game) {
    for _ in 0..16 {
        if game.state.pending == Pending::Attackers {
            return;
        }
        put_trigger_or_pass(game);
    }
    assert_eq!(game.state.pending, Pending::Attackers);
}

fn token_ids(game: &Game, token: Card, controller: Player) -> Vec<CardId> {
    game.observe(controller)
        .objects
        .iter()
        .filter(|object| {
            object.zone == Zone::Battlefield
                && object.card == token
                && object.controller == controller
                && object.is_token()
        })
        .map(|object| object.id)
        .collect()
}

#[test]
fn heaven_and_earth_price_x_independently_and_damage_the_live_layers() {
    let mut game = scenario(PLAYER);
    let spell = put(&mut game, PLAYER, "Heaven // Earth", Zone::Hand);
    let flyer = put(
        &mut game,
        PLAYER.other(),
        "Healer's Hawk",
        Zone::Battlefield,
    );
    let grounded = put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    reject(&mut game, split(spell, SplitHalf::Right));
    act(&mut game, split(spell, SplitHalf::Left));
    act(&mut game, Action::ChooseX { value: 1 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(flyer).zone, Zone::Graveyard);
    assert_eq!(game.object_view(grounded).damage, 0);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);

    reject(&mut game, split(spell, SplitHalf::Left));
    act(&mut game, split(spell, SplitHalf::Right));
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    assert_eq!(game.object_view(grounded).damage, 2);
}

#[test]
fn sandwurm_convergence_protects_its_controller_and_makes_own_end_step_wurms() {
    let mut game = scenario(PLAYER);
    let convergence = put(&mut game, PLAYER, "Sandwurm Convergence", Zone::Hand);
    let walker = put(
        &mut game,
        PLAYER,
        "Chandra, Awakened Inferno",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 6);
    let flyer = put(
        &mut game,
        PLAYER.other(),
        "Healer's Hawk",
        Zone::Battlefield,
    );
    let ground = put(
        &mut game,
        PLAYER.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    cast(&mut game, convergence, None);
    settle(&mut game);
    let wurm = Card::from_catalogue_id(17526);
    for _ in 0..32 {
        if !token_ids(&game, wurm, PLAYER).is_empty() {
            break;
        }
        let menu = game.legal_actions();
        if menu.contains(&Action::FinishAttackers) {
            act(&mut game, Action::FinishAttackers);
        } else if menu.contains(&Action::FinishBlockers) {
            act(&mut game, Action::FinishBlockers);
        } else {
            put_trigger_or_pass(&mut game);
        }
    }
    let tokens = token_ids(&game, wurm, PLAYER);
    assert_eq!(tokens.len(), 1);
    let token = game.object_view(tokens[0]);
    assert_eq!((token.power, token.toughness, token.colors), (5, 5, 16));
    assert!(token.has_subtype("Wurm"));

    for _ in 0..20 {
        if game.state.pending == Pending::Attackers && game.state.active == PLAYER.other() {
            break;
        }
        put_trigger_or_pass(&mut game);
    }
    assert_eq!(game.state.pending, Pending::Attackers);
    assert_eq!(game.state.active, PLAYER.other());
    reject(&mut game, Action::Attack { card: flyer });
    let protected = game.object_ref(walker);
    reject(
        &mut game,
        Action::AttackPlaneswalker {
            card: flyer,
            defender: protected,
        },
    );
    act(&mut game, Action::Attack { card: ground });
}

#[test]
fn trial_of_strength_makes_a_beast_and_returns_when_cartouche_fights() {
    let mut game = scenario(PLAYER);
    let trial = put(&mut game, PLAYER, "Trial of Strength", Zone::Hand);
    let cartouche = put(&mut game, PLAYER, "Cartouche of Strength", Zone::Hand);
    let enemy = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut game, trial, None);
    settle(&mut game);
    let beasts = token_ids(&game, Card::from_catalogue_id(17523), PLAYER);
    assert_eq!(beasts.len(), 1);
    let beast = beasts[0];
    let token = game.object_view(beast);
    assert_eq!((token.power, token.toughness, token.colors), (4, 2, 16));
    cast(&mut game, cartouche, Some(Target::Card(beast)));

    let mut chose_fight = false;
    for _ in 0..30 {
        if game.object_view(trial).zone == Zone::Hand
            && game.state.stack.is_empty()
            && game.state.pending == Pending::Priority
            && chose_fight
        {
            break;
        }
        let menu = game.legal_actions();
        let target = Action::ChooseTarget {
            target: Target::Card(enemy),
        };
        let fight = Action::ChooseOptional { accept: true };
        if menu.contains(&target) {
            act(&mut game, target);
        } else if menu.contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        } else if menu.contains(&fight) {
            chose_fight = true;
            act(&mut game, fight);
        } else {
            put_trigger_or_pass(&mut game);
        }
    }
    assert!(chose_fight);
    assert_eq!(game.object_view(trial).zone, Zone::Hand);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert!(!game.on_battlefield(beast));
}

#[test]
fn rhonas_needs_another_power_four_creature_and_can_pump_that_creature() {
    let mut game = scenario(PLAYER);
    let rhonas = put(
        &mut game,
        PLAYER,
        "Rhonas the Indomitable",
        Zone::Battlefield,
    );
    let bear = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    put(
        &mut game,
        PLAYER.other(),
        "Shivan Dragon",
        Zone::Battlefield,
    );
    let mut unassisted = game.clone();
    pass_to_attackers(&mut unassisted);
    reject(&mut unassisted, Action::Attack { card: rhonas });

    activate(&mut game, rhonas, 0, &[Target::Card(bear)]);
    settle(&mut game);
    let target = game.object_view(bear);
    assert_eq!((target.power, target.toughness), (4, 2));
    assert!(target.keywords.contains(Keywords::TRAMPLE));
    let source = game.object_view(rhonas);
    assert!(
        source
            .keywords
            .contains(Keywords::DEATHTOUCH.union(Keywords::INDESTRUCTIBLE))
    );
    pass_to_attackers(&mut game);
    act(&mut game, Action::Attack { card: rhonas });
}

#[test]
fn nissa_uses_paid_x_and_live_loyalty_and_animates_lands_until_cleanup() {
    let mut game = scenario(PLAYER);
    let nissa = put(&mut game, PLAYER, "Nissa, Steward of Elements", Zone::Hand);
    let top = put(&mut game, PLAYER, "Grizzly Bears", Zone::Library);
    let first = put(&mut game, PLAYER, "Forest", Zone::Battlefield);
    let second = put(&mut game, PLAYER, "Island", Zone::Battlefield);
    game.state.objects[first as usize].tapped = true;
    game.state.objects[second as usize].tapped = true;
    act(&mut game, Action::AnnounceCast { card: nissa });
    act(&mut game, Action::ChooseX { value: 6 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(nissa, CounterKind::Loyalty), 6);

    let mut scry = game.clone();
    activate(&mut scry, nissa, 0, &[]);
    pass_pair(&mut scry);
    assert_eq!(scry.counter_count(nissa, CounterKind::Loyalty), 8);
    assert_eq!(
        scry.observe(PLAYER).library_choice.unwrap().remaining.len(),
        2
    );
    assert!(scry.observe(PLAYER.other()).library_choice.is_none());

    let mut select = game.clone();
    activate(&mut select, nissa, 1, &[]);
    pass_pair(&mut select);
    assert_eq!(
        select.observe(PLAYER).library_selection.unwrap().candidates,
        [select.object_ref(top)]
    );
    assert!(select.observe(PLAYER.other()).library_selection.is_none());
    act(&mut select, Action::SelectLibrary { card: top });
    if select
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut select, Action::FinishLibrarySelection);
    }
    assert!(select.on_battlefield(top));

    activate(
        &mut game,
        nissa,
        2,
        &[Target::Card(first), Target::Card(second)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(nissa).zone, Zone::Graveyard);
    for land in [first, second] {
        let land = game.object_view(land);
        assert!(!land.tapped);
        assert_eq!(land.kinds & 3, 3);
        assert!(land.has_subtype("Elemental"));
        assert_eq!((land.power, land.toughness), (5, 5));
        assert!(
            land.keywords
                .contains(Keywords::FLYING.union(Keywords::HASTE))
        );
    }
}

#[test]
fn rags_and_riches_reduce_the_board_then_require_the_opponents_choice() {
    let mut game = scenario(PLAYER);
    let spell = put(&mut game, PLAYER, "Rags // Riches", Zone::Hand);
    let bear = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    let ordinary = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield);
    let hexproof = put(
        &mut game,
        PLAYER.other(),
        "Carnage Tyrant",
        Zone::Battlefield,
    );
    act(&mut game, split(spell, SplitHalf::Left));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(game.object_view(ordinary).power, 1);
    assert_eq!(game.object_view(hexproof).power, 5);

    act(&mut game, split(spell, SplitHalf::Right));
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(PLAYER.other()));
    let choice = Action::ChooseEffectObject {
        object: game.object_ref(hexproof),
    };
    assert!(game.legal_actions().contains(&Action::ChooseEffectObject {
        object: game.object_ref(ordinary),
    }));
    act(&mut game, choice);
    settle(&mut game);
    assert_eq!(game.object_view(hexproof).controller, PLAYER);
    assert_eq!(game.object_view(ordinary).controller, PLAYER.other());
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
}

fn cast_half(game: &mut Game, card: CardId, half: SplitHalf, targets: &[Target]) {
    act(game, split(card, half));
    for &target in targets {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

fn until_blockers(game: &mut Game) {
    for _ in 0..16 {
        if game.state.pending == Pending::Blockers {
            return;
        }
        put_trigger_or_pass(game);
    }
    assert_eq!(game.state.pending, Pending::Blockers);
}

fn advance_step(game: &mut Game, active: Player, step: Step) {
    for _ in 0..72 {
        if game.state.step == step
            && game.state.active == active
            && game.state.pending == Pending::Priority
        {
            return;
        }
        let menu = game.legal_actions();
        if menu.contains(&Action::FinishAttackers) {
            act(game, Action::FinishAttackers);
        } else if menu.contains(&Action::FinishBlockers) {
            act(game, Action::FinishBlockers);
        } else {
            put_trigger_or_pass(game);
        }
    }
    panic!("did not reach {active:?} {step:?}");
}

#[test]
fn destined_protects_a_creature_and_lead_requires_each_able_blocker() {
    let mut game = scenario(PLAYER);
    let split_card = put(&mut game, PLAYER, "Destined // Lead", Zone::Hand);
    let attacker = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    let blockers = [
        put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield),
        put(
            &mut game,
            PLAYER.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        ),
    ];
    cast_half(
        &mut game,
        split_card,
        SplitHalf::Left,
        &[Target::Card(attacker)],
    );
    settle(&mut game);
    let protected = game.object_view(attacker);
    assert_eq!((protected.power, protected.toughness), (3, 2));
    assert!(protected.keywords.contains(Keywords::INDESTRUCTIBLE));
    cast_half(
        &mut game,
        split_card,
        SplitHalf::Right,
        &[Target::Card(attacker)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(split_card).zone, Zone::Exile);
    pass_to_attackers(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    until_blockers(&mut game);
    for blocker in blockers {
        reject(&mut game, Action::FinishBlockers);
        act(&mut game, Action::Block { blocker, attacker });
    }
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn mouth_supplies_feed_with_a_hippo_and_feed_counts_only_current_own_large_creatures() {
    let mut game = scenario(PLAYER);
    let split_card = put(&mut game, PLAYER, "Mouth // Feed", Zone::Hand);
    put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield);
    cast_half(&mut game, split_card, SplitHalf::Left, &[]);
    settle(&mut game);
    let hippos = token_ids(&game, Card::from_catalogue_id(17524), PLAYER);
    assert_eq!(hippos.len(), 1);
    let hippo = game.object_view(hippos[0]);
    assert_eq!((hippo.power, hippo.toughness, hippo.colors), (3, 3, 16));

    let before = game.state.players[PLAYER.index()].cards_drawn_this_turn;
    cast_half(&mut game, split_card, SplitHalf::Right, &[]);
    settle(&mut game);
    assert_eq!(
        game.state.players[PLAYER.index()].cards_drawn_this_turn - before,
        2
    );
    assert_eq!(game.object_view(split_card).zone, Zone::Exile);
}

#[test]
fn onward_doubles_live_power_and_victory_adds_both_damage_steps() {
    let mut game = scenario(PLAYER);
    let split_card = put(&mut game, PLAYER, "Onward // Victory", Zone::Hand);
    let creature = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    cast_half(
        &mut game,
        split_card,
        SplitHalf::Left,
        &[Target::Card(creature)],
    );
    settle(&mut game);
    assert_eq!(
        (
            game.object_view(creature).power,
            game.object_view(creature).toughness
        ),
        (4, 2)
    );
    cast_half(
        &mut game,
        split_card,
        SplitHalf::Right,
        &[Target::Card(creature)],
    );
    settle(&mut game);
    assert!(
        game.object_view(creature)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    pass_to_attackers(&mut game);
    act(&mut game, Action::Attack { card: creature });
    act(&mut game, Action::FinishAttackers);
    advance_step(&mut game, PLAYER, Step::Main2);
    assert_eq!(game.state.players[PLAYER.other().index()].life, 12);
    assert_eq!(game.object_view(split_card).zone, Zone::Exile);
}

#[test]
fn prepare_untaps_and_grants_lifelink_then_fight_pairs_both_controls() {
    let mut game = scenario(PLAYER);
    let split_card = put(&mut game, PLAYER, "Prepare // Fight", Zone::Hand);
    let ally = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield);
    game.state.objects[ally as usize].tapped = true;
    cast_half(
        &mut game,
        split_card,
        SplitHalf::Left,
        &[Target::Card(ally)],
    );
    settle(&mut game);
    let prepared = game.object_view(ally);
    assert_eq!((prepared.power, prepared.toughness), (4, 4));
    assert!(!prepared.tapped);
    assert!(prepared.keywords.contains(Keywords::LIFELINK));

    cast_half(
        &mut game,
        split_card,
        SplitHalf::Right,
        &[Target::Card(ally), Target::Card(enemy)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(ally).damage, 3);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.state.players[PLAYER.index()].life, 24);
    assert_eq!(game.object_view(split_card).zone, Zone::Exile);
}

#[test]
fn reduce_asks_the_spells_controller_to_pay_and_rubble_locks_only_selected_lands() {
    let mut game = scenario(PLAYER);
    let split_card = put(&mut game, PLAYER, "Reduce // Rubble", Zone::Hand);
    let burn = put(&mut game, PLAYER.other(), "Shock", Zone::Hand);
    let land = put(&mut game, PLAYER.other(), "Forest", Zone::Battlefield);
    let untouched = put(&mut game, PLAYER.other(), "Island", Zone::Battlefield);
    for card in [land, untouched] {
        game.state.objects[card as usize].tapped = true;
    }
    act(&mut game, Action::Pass);
    cast(&mut game, burn, Some(Target::Player(PLAYER)));
    act(&mut game, Action::Pass);
    cast_half(
        &mut game,
        split_card,
        SplitHalf::Left,
        &[Target::Spell(burn)],
    );
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(PLAYER.other()));
    act(&mut game, Action::DeclineEffectPayment);
    settle(&mut game);
    assert_eq!(game.state.players[PLAYER.index()].life, 20);
    assert_eq!(game.object_view(burn).zone, Zone::Graveyard);

    cast_half(
        &mut game,
        split_card,
        SplitHalf::Right,
        &[Target::Card(land)],
    );
    settle(&mut game);
    advance_step(&mut game, PLAYER.other(), Step::Upkeep);
    assert!(game.object_view(land).tapped);
    assert!(!game.object_view(untouched).tapped);
    assert_eq!(game.object_view(split_card).zone, Zone::Exile);
}

#[test]
fn spring_finds_a_tapped_basic_and_mind_is_instant_aftermath_draw() {
    let mut game = scenario(PLAYER);
    let split_card = put(&mut game, PLAYER, "Spring // Mind", Zone::Hand);
    let basic = put(&mut game, PLAYER, "Island", Zone::Library);
    let nonbasic = put(&mut game, PLAYER, "Stomping Ground", Zone::Library);
    reject(&mut game, split(split_card, SplitHalf::Right));
    cast_half(&mut game, split_card, SplitHalf::Left, &[]);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: nonbasic });
    act(&mut game, Action::ChooseSearch { card: basic });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(basic).zone, Zone::Battlefield);
    assert!(game.object_view(basic).tapped);
    assert_eq!(game.object_view(nonbasic).zone, Zone::Library);

    advance_step(&mut game, PLAYER.other(), Step::Upkeep);
    act(&mut game, Action::Pass);
    game.state.players[PLAYER.index()].mana = [8; 6];
    let before = game.state.players[PLAYER.index()].cards_drawn_this_turn;
    cast_half(&mut game, split_card, SplitHalf::Right, &[]);
    settle(&mut game);
    assert_eq!(
        game.state.players[PLAYER.index()].cards_drawn_this_turn - before,
        2
    );
    assert_eq!(game.object_view(split_card).zone, Zone::Exile);
}

#[test]
fn start_makes_vigilant_warriors_and_finish_sacrifices_as_a_cost() {
    let mut game = scenario(PLAYER);
    let split_card = put(&mut game, PLAYER, "Start // Finish", Zone::Hand);
    let enemy = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield);
    cast_half(&mut game, split_card, SplitHalf::Left, &[]);
    settle(&mut game);
    let warriors = token_ids(&game, Card::from_catalogue_id(16002), PLAYER);
    assert_eq!(warriors.len(), 2);
    for &warrior in &warriors {
        let warrior = game.object_view(warrior);
        assert_eq!(
            (warrior.power, warrior.toughness, warrior.colors),
            (1, 1, 1)
        );
        assert!(warrior.keywords.contains(Keywords::VIGILANCE));
    }

    act(&mut game, split(split_card, SplitHalf::Right));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let victim = game.object_ref(warriors[0]);
    act(&mut game, Action::ChooseAdditionalCost { object: victim });
    pay(&mut game);
    assert!(!game.on_battlefield(warriors[0]));
    assert!(game.on_battlefield(enemy));
    settle(&mut game);
    assert!(game.on_battlefield(warriors[1]));
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(split_card).zone, Zone::Exile);
}
