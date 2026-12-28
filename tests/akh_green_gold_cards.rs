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

    let mut negative = game.clone();
    let weak = put(
        &mut negative,
        PLAYER.other(),
        "Oashra Cultivator",
        Zone::Battlefield,
    );
    let disfigure = put(&mut negative, PLAYER, "Disfigure", Zone::Hand);
    cast(&mut negative, disfigure, Some(Target::Card(weak)));
    settle(&mut negative);
    assert_eq!(stats(&negative, weak), (-2, 1));
    cast_half(
        &mut negative,
        split_card,
        SplitHalf::Left,
        &[Target::Card(weak)],
    );
    settle(&mut negative);
    assert_eq!(stats(&negative, weak), (-2, 1));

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
    act(&mut game, Action::DeclineResolutionMana);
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

fn stats(game: &Game, card: CardId) -> (i128, i128) {
    let object = game.object_view(card);
    (object.power, object.toughness)
}

fn drain_triggers(game: &mut Game) {
    for _ in 0..12 {
        let Some(trigger) = game
            .legal_actions()
            .into_iter()
            .find(|action| matches!(action, Action::PutTrigger { .. }))
        else {
            return;
        };
        act(game, trigger);
    }
    panic!("trigger-ordering budget exhausted");
}

fn trigger_target(game: &mut Game, card: CardId) {
    let target = Action::ChooseTarget {
        target: Target::Card(card),
    };
    for _ in 0..12 {
        if game.legal_actions().contains(&target) {
            act(game, target);
            return;
        }
        put_trigger_or_pass(game);
    }
    panic!("missing trigger target {card}");
}

fn finish_trigger_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn attack_and_choose_exert(game: &mut Game, card: CardId, exert: bool) {
    pass_to_attackers(game);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
    act(game, Action::ChooseAttackExert { exert });
    drain_triggers(game);
}

#[test]
fn ahn_crop_champion_untaps_other_controlled_creatures_on_exert() {
    let mut game = scenario(PLAYER);
    let champion = put(&mut game, PLAYER, "Ahn-Crop Champion", Zone::Battlefield);
    let ally = put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield);
    for card in [ally, enemy] {
        game.state.objects[card as usize].tapped = true;
    }
    let mut decline = game.clone();
    attack_and_choose_exert(&mut decline, champion, false);
    settle(&mut decline);
    assert!(decline.object_view(ally).tapped);
    attack_and_choose_exert(&mut game, champion, true);
    settle(&mut game);
    assert!(!game.object_view(ally).tapped);
    assert!(game.object_view(enemy).tapped);
    assert!(game.object_view(champion).tapped);
    advance_step(&mut game, PLAYER, Step::Upkeep);
    assert!(game.object_view(champion).tapped);
}

#[test]
fn bitterblade_and_hooded_exert_only_when_chosen() {
    for (name, before, after, deathtouch) in [
        ("Bitterblade Warrior", (2, 2), (3, 2), true),
        ("Hooded Brawler", (3, 2), (5, 4), false),
    ] {
        let mut game = scenario(PLAYER);
        let source = put(&mut game, PLAYER, name, Zone::Battlefield);
        let mut decline = game.clone();
        attack_and_choose_exert(&mut decline, source, false);
        settle(&mut decline);
        assert_eq!(stats(&decline, source), before);

        attack_and_choose_exert(&mut game, source, true);
        settle(&mut game);
        assert_eq!(stats(&game, source), after);
        assert_eq!(
            game.object_view(source)
                .keywords
                .contains(Keywords::DEATHTOUCH),
            deathtouch
        );
        advance_step(&mut game, PLAYER.other(), Step::Upkeep);
        assert_eq!(stats(&game, source), before);
        assert!(
            !game
                .object_view(source)
                .keywords
                .contains(Keywords::DEATHTOUCH)
        );
    }
}

#[test]
fn champion_and_watchful_naga_turn_exert_into_private_deploy_and_draw() {
    let mut game = scenario(PLAYER);
    let source = put(&mut game, PLAYER, "Champion of Rhonas", Zone::Battlefield);
    let creature = put(&mut game, PLAYER, "Shivan Dragon", Zone::Hand);
    let spell = put(&mut game, PLAYER, "Shock", Zone::Hand);
    attack_and_choose_exert(&mut game, source, true);
    pass_pair(&mut game);
    assert!(
        game.observe(PLAYER.other())
            .effect_choice
            .as_ref()
            .is_none_or(|choice| choice.candidates.is_empty())
    );
    let noncreature = game.object_ref(spell);
    reject(
        &mut game,
        Action::PutHandCreature {
            object: noncreature,
        },
    );
    let chosen = game.object_ref(creature);
    act(&mut game, Action::PutHandCreature { object: chosen });
    if game.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut game, Action::FinishEffectChoice);
    }
    settle(&mut game);
    assert!(game.on_battlefield(creature));
    assert!(!game.object_view(creature).entered_from_cast_spell);

    let mut game = scenario(PLAYER);
    let naga = put(&mut game, PLAYER, "Watchful Naga", Zone::Battlefield);
    let top = put(&mut game, PLAYER, "Island", Zone::Library);
    attack_and_choose_exert(&mut game, naga, true);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
}

#[test]
fn benefaction_reveals_five_and_selects_one_creature_and_one_enchantment() {
    let mut game = scenario(PLAYER);
    let spell = put(&mut game, PLAYER, "Benefaction of Rhonas", Zone::Hand);
    let giant = put(&mut game, PLAYER, "Hill Giant", Zone::Library);
    let bear = put(&mut game, PLAYER, "Grizzly Bears", Zone::Library);
    let aura = put(&mut game, PLAYER, "Cartouche of Strength", Zone::Library);
    let land = put(&mut game, PLAYER, "Island", Zone::Library);
    let fifth = put(&mut game, PLAYER, "Shock", Zone::Library);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    let public = game.observe(PLAYER.other()).library_selection.unwrap();
    assert_eq!(public.candidates.len(), 3);
    assert!(public.candidates.contains(&game.object_ref(aura)));
    act(&mut game, Action::SelectLibrary { card: bear });
    reject(&mut game, Action::SelectLibrary { card: giant });
    act(&mut game, Action::SelectLibrary { card: aura });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    for card in [bear, aura] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    for card in [giant, land, fifth] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn bounty_of_the_luxa_alternates_between_a_draw_and_fixed_simultaneous_mana() {
    let mut game = scenario(PLAYER);
    let bounty = put(&mut game, PLAYER, "Bounty of the Luxa", Zone::Hand);
    cast(&mut game, bounty, None);
    settle(&mut game);
    for (expected_flood, expected_drawn) in [(1, 1), (0, 0)] {
        advance_step(&mut game, PLAYER.other(), Step::Main1);
        assert_eq!(
            game.counter_count(bounty, CounterKind::Flood),
            1 - expected_flood
        );
        advance_step(&mut game, PLAYER, Step::Draw);
        settle(&mut game);
        let before = game.state.players[PLAYER.index()].cards_drawn_this_turn;
        advance_step(&mut game, PLAYER, Step::Main1);
        settle(&mut game);
        assert_eq!(
            game.counter_count(bounty, CounterKind::Flood),
            expected_flood
        );
        assert_eq!(
            game.state.players[PLAYER.index()].cards_drawn_this_turn - before,
            expected_drawn
        );
        assert_eq!(
            game.state.players[PLAYER.index()].mana,
            if expected_flood == 0 {
                [0, 1, 0, 0, 1, 1]
            } else {
                [0; 6]
            },
        );
    }
}

fn mana_action(card: CardId, production: Mana, payment: Counters) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        counter_payment: payment,
        payment: [0; 6],
        production,
    }
}

#[test]
fn channeler_can_spend_its_own_entry_counters_for_colored_mana() {
    let mut game = scenario(PLAYER);
    let initiate = put(&mut game, PLAYER, "Channeler Initiate", Zone::Hand);
    cast(&mut game, initiate, None);
    trigger_target(&mut game, initiate);
    finish_trigger_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(initiate, CounterKind::MinusOne), 3);
    assert_eq!(stats(&game, initiate), (0, 1));

    advance_step(&mut game, PLAYER.other(), Step::Upkeep);
    advance_step(&mut game, PLAYER, Step::Main1);
    let action = game
        .legal_actions()
        .into_iter()
        .find(|action| {
            matches!(action, Action::ActivateMana { card, production, .. }
            if *card == initiate && *production == [0, 1, 0, 0, 0, 0])
        })
        .expect("blue counter-funded mana activation");
    act(&mut game, action);
    assert_eq!(game.counter_count(initiate, CounterKind::MinusOne), 2);
    assert_eq!(game.state.players[PLAYER.index()].mana, [0, 1, 0, 0, 0, 0]);
    assert!(game.object_view(initiate).tapped);
}

#[test]
fn crocodile_and_exemplar_place_own_counters_then_attack_independently() {
    let mut game = scenario(PLAYER);
    let crocodile = put(&mut game, PLAYER, "Crocodile of the Crossing", Zone::Hand);
    let exemplar = put(&mut game, PLAYER, "Exemplar of Strength", Zone::Hand);
    let ally = put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    cast(&mut game, crocodile, None);
    trigger_target(&mut game, ally);
    finish_trigger_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(ally, CounterKind::MinusOne), 1);
    let mut fast = game.clone();
    pass_to_attackers(&mut fast);
    act(&mut fast, Action::Attack { card: crocodile });

    cast(&mut game, exemplar, None);
    trigger_target(&mut game, exemplar);
    finish_trigger_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(exemplar, CounterKind::MinusOne), 3);
    advance_step(&mut game, PLAYER.other(), Step::Upkeep);
    advance_step(&mut game, PLAYER, Step::Main1);
    pass_to_attackers(&mut game);
    act(&mut game, Action::Attack { card: exemplar });
    act(&mut game, Action::FinishAttackers);
    drain_triggers(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(exemplar, CounterKind::MinusOne), 2);
    assert_eq!(game.state.players[PLAYER.index()].life, 21);
}

#[test]
fn decimator_removes_an_allied_counter_and_places_one_on_the_actual_defender() {
    let mut game = scenario(PLAYER);
    let beetle = put(&mut game, PLAYER, "Decimator Beetle", Zone::Hand);
    let ally = put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    let defender = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield);
    let walker = put(
        &mut game,
        PLAYER.other(),
        "Chandra, Awakened Inferno",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 6);
    cast(&mut game, beetle, None);
    trigger_target(&mut game, ally);
    finish_trigger_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(ally, CounterKind::MinusOne), 1);
    advance_step(&mut game, PLAYER.other(), Step::Upkeep);
    advance_step(&mut game, PLAYER, Step::Main1);
    pass_to_attackers(&mut game);
    let walker = game.object_ref(walker);
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: beetle,
            defender: walker,
        },
    );
    act(&mut game, Action::FinishAttackers);
    trigger_target(&mut game, ally);
    trigger_target(&mut game, defender);
    finish_trigger_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(ally, CounterKind::MinusOne), 0);
    assert_eq!(game.counter_count(defender, CounterKind::MinusOne), 1);
}

#[test]
fn greatmaw_removes_only_one_other_counter_when_a_batch_is_put_on_it() {
    let mut game = scenario(PLAYER);
    let greatmaw = put(&mut game, PLAYER, "Defiant Greatmaw", Zone::Hand);
    let ally = put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    game.add_counter(ally, CounterKind::MinusOne, 2);
    cast(&mut game, greatmaw, None);
    trigger_target(&mut game, greatmaw);
    finish_trigger_targets(&mut game);
    trigger_target(&mut game, ally);
    finish_trigger_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(greatmaw, CounterKind::MinusOne), 2);
    assert_eq!(game.counter_count(ally, CounterKind::MinusOne), 1);
}

#[test]
fn hapatras_mark_grants_hexproof_and_removes_only_minus_counters() {
    let mut game = scenario(PLAYER);
    let mark = put(&mut game, PLAYER, "Hapatra's Mark", Zone::Hand);
    let bear = put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield);
    let burn = put(&mut game, PLAYER.other(), "Shock", Zone::Hand);
    game.add_counter(bear, CounterKind::MinusOne, 2);
    game.add_counter(bear, CounterKind::Stun, 1);
    act(&mut game, Action::Pass);
    cast(&mut game, burn, Some(Target::Card(bear)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: mark });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    finish_trigger_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(bear, CounterKind::MinusOne), 0);
    assert_eq!(game.counter_count(bear, CounterKind::Stun), 1);
    assert!(game.object_view(bear).keywords.contains(Keywords::HEXPROOF));
    assert_eq!(game.object_view(bear).damage, 0);
}

#[test]
fn hapatra_combat_counters_and_own_counter_packets_make_exact_snakes() {
    let mut game = scenario(PLAYER);
    let hapatra = put(
        &mut game,
        PLAYER,
        "Hapatra, Vizier of Poisons",
        Zone::Battlefield,
    );
    let enemy = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield);
    let snake = Card::from_catalogue_id(17525);
    pass_to_attackers(&mut game);
    act(&mut game, Action::Attack { card: hapatra });
    act(&mut game, Action::FinishAttackers);
    until_blockers(&mut game);
    act(&mut game, Action::FinishBlockers);
    trigger_target(&mut game, enemy);
    finish_trigger_targets(&mut game);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert!(token_ids(&decline, snake, PLAYER).is_empty());
    act(&mut game, Action::ChooseOptional { accept: true });
    drain_triggers(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(enemy, CounterKind::MinusOne), 1);
    let snakes = token_ids(&game, snake, PLAYER);
    assert_eq!(snakes.len(), 1);
    let token = game.object_view(snakes[0]);
    assert_eq!((token.power, token.toughness, token.colors), (1, 1, 16));
    assert!(token.keywords.contains(Keywords::DEATHTOUCH));
}

#[test]
fn harvest_season_counts_only_tapped_own_creatures_and_puts_basics_in_tapped() {
    let mut game = scenario(PLAYER);
    let season = put(&mut game, PLAYER, "Harvest Season", Zone::Hand);
    let elf = put(&mut game, PLAYER, "Llanowar Elves", Zone::Battlefield);
    let own_land = put(&mut game, PLAYER, "Forest", Zone::Battlefield);
    let enemy = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield);
    for card in [own_land, enemy] {
        game.state.objects[card as usize].tapped = true;
    }
    let island = put(&mut game, PLAYER, "Island", Zone::Library);
    let plains = put(&mut game, PLAYER, "Plains", Zone::Library);
    cast(&mut game, season, None);
    act(&mut game, Action::TapMana { card: elf });
    pass_pair(&mut game);
    act(&mut game, Action::ChooseSearch { card: island });
    reject(&mut game, Action::ChooseSearch { card: plains });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(island).zone, Zone::Battlefield);
    assert!(game.object_view(island).tapped);
    assert_eq!(game.object_view(plains).zone, Zone::Library);
}

#[test]
fn crop_captain_pumps_only_other_attackers() {
    let mut game = scenario(PLAYER);
    let captain = put(&mut game, PLAYER, "Honored Crop-Captain", Zone::Battlefield);
    let attackers_ally = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    let passive = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    pass_to_attackers(&mut game);
    for card in [captain, attackers_ally] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    drain_triggers(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, captain), (3, 2));
    assert_eq!(stats(&game, attackers_ally), (3, 2));
    assert_eq!(stats(&game, passive), (2, 2));
}

#[test]
fn hydra_embalms_as_a_white_trampling_zombie_and_drains_through_servant() {
    let mut game = scenario(PLAYER);
    let servant = put(&mut game, PLAYER, "Wayward Servant", Zone::Hand);
    let hydra = put(&mut game, PLAYER, "Honored Hydra", Zone::Graveyard);
    cast(&mut game, servant, None);
    settle(&mut game);
    assert_eq!(game.state.players[PLAYER.index()].life, 20);
    activate(&mut game, hydra, 0, &[]);
    assert_eq!(game.object_view(hydra).zone, Zone::Exile);
    settle(&mut game);
    drain_triggers(&mut game);
    settle(&mut game);
    let observation = game.observe(PLAYER);
    let copy = observation
        .objects
        .iter()
        .find(|object| {
            object.is_token() && object.name == "Honored Hydra" && object.zone == Zone::Battlefield
        })
        .expect("white Embalm Hydra");
    assert_eq!((copy.power, copy.toughness, copy.colors), (6, 6, 1));
    assert!(copy.has_subtype("Snake") && copy.has_subtype("Hydra") && copy.has_subtype("Zombie"));
    assert!(copy.keywords.contains(Keywords::TRAMPLE));
    assert_eq!(game.state.players[PLAYER.index()].life, 21);
    assert_eq!(game.state.players[PLAYER.other().index()].life, 19);
}

#[test]
fn charioteer_and_samut_grant_other_creatures_live_keywords() {
    let mut game = scenario(PLAYER);
    let charioteer = put(&mut game, PLAYER, "Khenra Charioteer", Zone::Hand);
    let samut = put(&mut game, PLAYER, "Samut, Voice of Dissent", Zone::Hand);
    let ally = put(&mut game, PLAYER, "Grizzly Bears", Zone::Hand);
    let enemy = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut game, charioteer, None);
    settle(&mut game);
    advance_step(&mut game, PLAYER.other(), Step::Main1);
    act(&mut game, Action::Pass);
    game.state.players[PLAYER.index()].mana = [8; 6];
    cast(&mut game, samut, None);
    settle(&mut game);
    assert!(
        game.object_view(samut).keywords.contains(
            Keywords::DOUBLE_STRIKE
                .union(Keywords::VIGILANCE)
                .union(Keywords::HASTE)
                .union(Keywords::TRAMPLE)
        )
    );
    assert!(
        !game
            .object_view(enemy)
            .keywords
            .intersects(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    advance_step(&mut game, PLAYER, Step::Main1);
    game.state.players[PLAYER.index()].mana = [8; 6];
    cast(&mut game, ally, None);
    settle(&mut game);
    assert!(
        game.object_view(ally)
            .keywords
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    game.state.objects[enemy as usize].tapped = true;
    activate(&mut game, samut, 0, &[Target::Card(enemy)]);
    settle(&mut game);
    assert!(!game.object_view(enemy).tapped);
    pass_to_attackers(&mut game);
    act(&mut game, Action::Attack { card: ally });
}

#[test]
fn manglehorn_destroys_an_artifact_and_taps_only_opposing_artifact_entries() {
    let mut game = scenario(PLAYER);
    let manglehorn = put(&mut game, PLAYER, "Manglehorn", Zone::Hand);
    let artifact = put(&mut game, PLAYER.other(), "Mind Stone", Zone::Battlefield);
    let own = put(&mut game, PLAYER, "Mind Stone", Zone::Hand);
    let opposing = put(&mut game, PLAYER.other(), "Mind Stone", Zone::Hand);
    let enemy_creature = put(&mut game, PLAYER.other(), "Grizzly Bears", Zone::Hand);
    cast(&mut game, manglehorn, None);
    trigger_target(&mut game, artifact);
    finish_trigger_targets(&mut game);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert!(decline.on_battlefield(artifact));
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    cast(&mut game, own, None);
    settle(&mut game);
    assert!(!game.object_view(own).tapped);

    advance_step(&mut game, PLAYER.other(), Step::Main1);
    game.state.players[PLAYER.other().index()].mana = [8; 6];
    cast(&mut game, opposing, None);
    settle(&mut game);
    assert!(game.object_view(opposing).tapped);
    cast(&mut game, enemy_creature, None);
    settle(&mut game);
    assert!(!game.object_view(enemy_creature).tapped);
}

#[test]
fn serpopard_keeps_own_creature_spells_uncounterable() {
    let mut game = scenario(PLAYER);
    let cat = put(&mut game, PLAYER, "Prowling Serpopard", Zone::Hand);
    let bear = put(&mut game, PLAYER, "Grizzly Bears", Zone::Hand);
    let cancel_cat = put(&mut game, PLAYER.other(), "Counterspell", Zone::Hand);
    let cancel_bear = put(&mut game, PLAYER.other(), "Counterspell", Zone::Hand);
    cast(&mut game, cat, None);
    act(&mut game, Action::Pass);
    cast(&mut game, cancel_cat, Some(Target::Spell(cat)));
    settle(&mut game);
    assert!(game.on_battlefield(cat));
    cast(&mut game, bear, None);
    act(&mut game, Action::Pass);
    cast(&mut game, cancel_bear, Some(Target::Spell(bear)));
    settle(&mut game);
    assert!(game.on_battlefield(bear));
}

#[test]
fn scaled_behemoth_rejects_opposing_targets_but_accepts_its_controllers_spell() {
    let mut game = scenario(PLAYER);
    let behemoth = put(&mut game, PLAYER, "Scaled Behemoth", Zone::Hand);
    let giant = put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    let own = put(&mut game, PLAYER, "Giant Growth", Zone::Hand);
    let burn = put(&mut game, PLAYER.other(), "Shock", Zone::Hand);
    cast(&mut game, behemoth, None);
    settle(&mut game);
    assert_eq!(stats(&game, behemoth), (6, 7));
    cast(&mut game, own, Some(Target::Card(behemoth)));
    settle(&mut game);
    assert_eq!(stats(&game, behemoth), (9, 10));
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: burn });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(behemoth),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    finish_trigger_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(giant).damage, 2);
}

#[test]
fn cycling_shefet_searches_then_draws_and_vizier_triggers_once_for_discard() {
    let mut game = scenario(PLAYER);
    let vizier = put(&mut game, PLAYER, "Shadowstorm Vizier", Zone::Battlefield);
    let monitor = put(&mut game, PLAYER, "Shefet Monitor", Zone::Hand);
    let desert = put(&mut game, PLAYER, "Scavenger Grounds", Zone::Library);
    let before = game.state.players[PLAYER.index()].cards_drawn_this_turn;
    activate(&mut game, monitor, 0, &[]);
    assert_eq!(game.object_view(monitor).zone, Zone::Graveyard);
    for _ in 0..12 {
        if game
            .legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
        {
            break;
        }
        put_trigger_or_pass(&mut game);
    }
    act(&mut game, Action::ChooseOptional { accept: true });
    act(&mut game, Action::ChooseSearch { card: desert });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    drain_triggers(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(desert).zone, Zone::Battlefield);
    assert!(!game.object_view(desert).tapped);
    assert_eq!(stats(&game, vizier), (2, 4));
    assert_eq!(
        game.state.players[PLAYER.index()].cards_drawn_this_turn - before,
        1
    );
}

#[test]
fn shed_weakness_can_leave_or_remove_one_minus_counter_after_pumping() {
    let mut game = scenario(PLAYER);
    let spell = put(&mut game, PLAYER, "Shed Weakness", Zone::Hand);
    let target = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield);
    game.add_counter(target, CounterKind::MinusOne, 2);
    cast(&mut game, spell, Some(Target::Card(target)));
    pass_pair(&mut game);
    assert_eq!(stats(&game, target), (3, 3));
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.counter_count(target, CounterKind::MinusOne), 2);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.counter_count(target, CounterKind::MinusOne), 1);
    assert_eq!(stats(&game, target), (4, 4));
}

#[test]
fn sixth_sense_lets_an_opposing_enchanted_creature_controller_draw() {
    let mut game = scenario(PLAYER);
    let aura = put(&mut game, PLAYER, "Sixth Sense", Zone::Hand);
    put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    let enemy = put(
        &mut game,
        PLAYER.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    cast(&mut game, aura, Some(Target::Card(enemy)));
    settle(&mut game);
    advance_step(&mut game, PLAYER.other(), Step::Main1);
    pass_to_attackers(&mut game);
    act(&mut game, Action::Attack { card: enemy });
    act(&mut game, Action::FinishAttackers);
    until_blockers(&mut game);
    act(&mut game, Action::FinishBlockers);
    let before = game.state.players[PLAYER.other().index()].cards_drawn_this_turn;
    advance_step(&mut game, PLAYER.other(), Step::CombatDamage);
    assert_eq!(game.state.players[PLAYER.index()].life, 18);
    assert_eq!(game.state.stack.len(), 1);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(PLAYER.other()));
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(
        game.state.players[PLAYER.other().index()].cards_drawn_this_turn - before,
        1
    );
    assert_eq!(game.state.players[PLAYER.index()].cards_drawn_this_turn, 0);
}

#[test]
fn synchronized_strike_untaps_two_distinct_creatures_and_pumps_both() {
    let mut game = scenario(PLAYER);
    let strike = put(&mut game, PLAYER, "Synchronized Strike", Zone::Hand);
    let ally = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield);
    for target in [ally, enemy] {
        game.state.objects[target as usize].tapped = true;
    }
    act(&mut game, Action::AnnounceCast { card: strike });
    let first = Action::ChooseTarget {
        target: Target::Card(ally),
    };
    act(&mut game, first.clone());
    reject(&mut game, first);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    finish_trigger_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert!(!game.object_view(ally).tapped && !game.object_view(enemy).tapped);
    assert_eq!(stats(&game, ally), (4, 4));
    assert_eq!(stats(&game, enemy), (5, 5));
}

#[test]
fn weaver_taps_for_exactly_two_colorless_mana() {
    let mut game = scenario(PLAYER);
    let weaver = put(&mut game, PLAYER, "Weaver of Currents", Zone::Battlefield);
    game.state.players[PLAYER.index()].mana = [0; 6];
    reject(
        &mut game,
        mana_action(weaver, [0, 0, 0, 0, 2, 0], Counters::default()),
    );
    act(
        &mut game,
        mana_action(weaver, [0, 0, 0, 0, 0, 2], Counters::default()),
    );
    assert!(game.object_view(weaver).tapped);
    assert_eq!(game.state.players[PLAYER.index()].mana, [0, 0, 0, 0, 0, 2]);
    assert!(game.state.stack.is_empty());
}
