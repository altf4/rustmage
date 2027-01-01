//! Magic 2015 black and red card definitions exercised through gameplay.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn begin(g: &mut Game, step: Step) {
    g.begin_step(step);
    g.give_priority();
    g.prepare_triggers();
}

fn order(g: &mut Game) {
    for _ in 0..8 {
        if !matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    panic!("more triggers than expected");
}

fn attack(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn player(p: Player) -> Action {
    Action::ChooseTarget {
        target: Target::Player(p),
    }
}

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn finish(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

fn cost(g: &Game, id: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: g.object_ref(id),
    }
}

fn resolve(g: &mut Game, name: &str, recipient: Option<Target>) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    cast(g, card, recipient);
    settle(g);
    card
}

#[test]
fn act_on_impulse_grants_one_turn_of_ordinary_paid_casts_and_land_plays() {
    let mut g = scenario(P);
    let below = put(&mut g, P, "Forest", Zone::Library);
    let [land, other, spell] =
        ["Mountain", "Island", "Shock"].map(|name| put(&mut g, P, name, Zone::Library));
    resolve(&mut g, "Act on Impulse", None);
    assert_eq!(g.object_view(below).zone, Zone::Library);
    for id in [land, other, spell] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    let play = Action::PlayLand { card: land };
    let announce = Action::AnnounceExile { card: spell };
    let mut expired = g.clone();
    for _ in 0..2 {
        begin(&mut expired, Step::End);
        passes(&mut expired);
    }
    begin(&mut expired, Step::Main1);
    assert_eq!(expired.actor(), Some(P));
    expired.state.players[P.index()].mana = [8; 6];
    reject(&mut expired, play.clone());
    reject(&mut expired, announce.clone());
    g.state.players[P.index()].mana = [0; 6];
    reject(&mut g, announce.clone());
    act(&mut g, play);
    reject(&mut g, Action::PlayLand { card: other });
    act(&mut g, Action::TapMana { card: land });
    act(&mut g, announce);
    act(&mut g, player(Q));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.state.players[Q.index()].life, 18);
}

#[test]
fn aggressive_mining_stops_hand_and_exile_plays_and_draws_twice_for_one_land_per_turn() {
    let mut g = scenario(P);
    let mining = put(&mut g, P, "Aggressive Mining", Zone::Battlefield);
    let hand = put(&mut g, P, "Forest", Zone::Hand);
    let exile = put(&mut g, P, "Swamp", Zone::Library);
    resolve(&mut g, "Act on Impulse", None);
    for card in [hand, exile] {
        reject(&mut g, Action::PlayLand { card });
    }
    let other = put(&mut g, Q, "Plains", Zone::Battlefield);
    let [first, second] = ["Island", "Forest"].map(|name| put(&mut g, P, name, Zone::Battlefield));
    let invalid = cost(&g, other);
    let choice = cost(&g, first);
    act(&mut g, activate(mining, 0));
    reject(&mut g, invalid);
    act(&mut g, choice);
    finish(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    reject(&mut g, activate(mining, 0));
    settle(&mut g);
    assert_eq!(g.hand_count(P), 3);
    reject(&mut g, activate(mining, 0));
    begin(&mut g, Step::End);
    passes(&mut g);
    assert_eq!(g.state.active, Q);
    act(&mut g, Action::Pass);
    let choice = cost(&g, second);
    act(&mut g, activate(mining, 0));
    act(&mut g, choice);
    finish(&mut g);
    settle(&mut g);
    assert_eq!(g.hand_count(P), 5);
    let next = put(&mut g, Q, "Island", Zone::Hand);
    begin(&mut g, Step::Main1);
    act(&mut g, Action::PlayLand { card: next });
}

#[test]
fn in_garruks_wake_spares_friendly_walkers_and_bloodseeker_counts_only_dead_creatures() {
    let mut g = scenario(P);
    let source = resolve(&mut g, "Altac Bloodseeker", None);
    let [ours, theirs] = [P, Q].map(|owner| {
        let id = put(
            &mut g,
            owner,
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        g.add_counter(id, CounterKind::Loyalty, 4);
        id
    });
    let [a, b] = ["Hill Giant", "Bear Cub"].map(|name| put(&mut g, Q, name, Zone::Battlefield));
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    let wake = put(&mut g, P, "In Garruk's Wake", Zone::Hand);
    cast(&mut g, wake, None);
    passes(&mut g);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    for id in [theirs, a, b] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert!(g.on_battlefield(ours) && g.on_battlefield(land));
    settle(&mut g);
    assert_eq!(stats(&g, source), (6, 1));
    for keyword in [Keywords::HASTE, Keywords::FIRST_STRIKE] {
        assert!(g.keywords(source).contains(keyword));
    }
    attack(&mut g, &[source]);
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(stats(&g, source), (2, 1));
    for keyword in [Keywords::HASTE, Keywords::FIRST_STRIKE] {
        assert!(!g.keywords(source).contains(keyword));
    }
}

#[test]
fn an_aura_activates_brood_keeper_and_crucible_boosts_only_its_controllers_dragons() {
    let mut g = scenario(P);
    let keeper = put(&mut g, P, "Brood Keeper", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
    let fire = put(&mut g, P, "Crucible of Fire", Zone::Battlefield);
    let aura = resolve(&mut g, "Burning Anger", Some(Target::Card(keeper)));
    assert_eq!(g.controlled_token_ids(P).count(), 1);
    let dragon = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(stats(&g, dragon), (5, 5));
    assert_eq!(stats(&g, enemy), (5, 5));
    assert_eq!(stats(&g, keeper), (2, 3));
    assert!(g.has_subtype(dragon, "Dragon") && g.keywords(dragon).contains(Keywords::FLYING));
    assert_eq!(g.object_view(dragon).colors, colors::RED);
    act(&mut g, activate(dragon, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, dragon), (6, 5));
    g.move_object(fire, Zone::Graveyard);
    assert_eq!(stats(&g, dragon), (3, 2));
    let grant = Action::AnnounceAttachedAbility {
        grantor: g.object_ref(aura),
        ability: 0,
    };
    act(&mut g, grant);
    act(&mut g, player(Q));
    finish(&mut g);
    assert!(g.object_view(keeper).tapped && !g.object_view(aura).tapped);
    g.add_counter(keeper, CounterKind::PlusOne, 2);
    g.move_object(keeper, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 16);
}

#[test]
fn burning_anger_uses_the_bearers_lifelink_and_wall_of_limbs_sacrifices_for_last_power() {
    let mut g = scenario(P);
    let wall = put(&mut g, P, "Wall of Limbs", Zone::Battlefield);
    assert!(g.keywords(wall).contains(Keywords::DEFENDER));
    let child = put(&mut g, P, "Child of Night", Zone::Battlefield);
    let aura = resolve(&mut g, "Burning Anger", Some(Target::Card(child)));
    let grant = Action::AnnounceAttachedAbility {
        grantor: g.object_ref(aura),
        ability: 0,
    };
    act(&mut g, grant);
    act(&mut g, player(Q));
    finish(&mut g);
    g.move_object(aura, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 22);
    assert_eq!(stats(&g, wall), (1, 4));
    g.gain_life(P, 5);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(stats(&g, wall), (2, 5));
    act(&mut g, activate(wall, 0));
    reject(&mut g, target(child));
    act(&mut g, player(Q));
    finish(&mut g);
    assert_eq!(g.object_view(wall).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 16);
}

#[test]
fn caustic_tar_grants_the_lands_controller_a_choice_between_mana_and_life_loss() {
    let mut g = scenario(P);
    let land = put(&mut g, Q, "Island", Zone::Battlefield);
    let aura = resolve(&mut g, "Caustic Tar", Some(Target::Card(land)));
    let grant = Action::AnnounceAttachedAbility {
        grantor: g.object_ref(aura),
        ability: 0,
    };
    reject(&mut g, grant.clone());
    act(&mut g, Action::Pass);
    let mut mana = g.clone();
    act(&mut mana, Action::TapMana { card: land });
    reject(&mut mana, grant.clone());
    act(&mut g, grant);
    act(&mut g, player(P));
    finish(&mut g);
    assert!(g.object_view(land).tapped && !g.object_view(aura).tapped);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 17);
    assert_eq!(g.damage_dealt_this_turn(g.object_ref(land)), 0);
}

#[test]
fn chandra_burns_a_walker_and_optional_blocker_or_grants_a_top_card_for_the_turn() {
    let mut g = scenario(P);
    let source = resolve(&mut g, "Chandra, Pyromaster", None);
    assert_eq!(g.counter_count(source, CounterKind::Loyalty), 4);
    reject(&mut g, activate(source, 2));
    let land = put(&mut g, P, "Swamp", Zone::Library);
    let mut zero = g.clone();
    act(&mut zero, activate(source, 1));
    finish(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.counter_count(source, CounterKind::Loyalty), 4);
    assert_eq!(zero.object_view(land).zone, Zone::Exile);
    act(&mut zero, Action::PlayLand { card: land });
    reject(&mut zero, activate(source, 0));

    let walker = put(&mut g, Q, "Ajani, Caller of the Pride", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    act(&mut g, activate(source, 0));
    let mut player_only = g.clone();
    act(&mut player_only, player(Q));
    finish(&mut player_only);
    settle(&mut player_only);
    assert_eq!(player_only.state.players[Q.index()].life, 19);
    assert!(player_only.can_block_pair(blocker, attacker));
    act(&mut g, target(walker));
    reject(&mut g, target(attacker));
    act(&mut g, target(blocker));
    finish(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::Loyalty), 5);
    settle(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 3);
    assert_eq!(g.object_view(blocker).damage, 1);
    attack(&mut g, &[attacker]);
    passes(&mut g);
    reject(&mut g, Action::Block { blocker, attacker });
}

#[test]
fn chandras_ultimate_exiles_ten_and_offers_three_independent_free_copies() {
    let mut g = scenario(P);
    let source = resolve(&mut g, "Chandra, Pyromaster", None);
    g.add_counter(source, CounterKind::Loyalty, 3);
    let below = put(&mut g, P, "Shock", Zone::Library);
    for _ in 0..8 {
        put(&mut g, P, "Mountain", Zone::Library);
    }
    let shock = put(&mut g, P, "Shock", Zone::Library);
    let alternate = put(&mut g, P, "Divination", Zone::Library);
    act(&mut g, activate(source, 2));
    finish(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    g.state.players[P.index()].mana = [0; 6];
    passes(&mut g);
    assert_eq!(g.object_view(alternate).zone, Zone::Exile);
    assert_eq!(g.object_view(below).zone, Zone::Library);
    assert_eq!(g.state.players[P.index()].library.len(), 9);
    let object = g.object_ref(shock);
    act(&mut g, Action::ChooseEffectObject { object });
    let copies = g.observe(P).resolution_free_casts.unwrap().remaining;
    assert_eq!(copies.len(), 3);
    let mut none = g.clone();
    act(&mut none, Action::FinishResolutionCasts);
    settle(&mut none);
    assert_eq!(none.state.players[Q.index()].life, 20);
    for (object, who) in copies.into_iter().zip([Q, P, Q]) {
        act(
            &mut g,
            Action::CastExiledDuringResolution {
                object,
                face: CastFace::Normal,
            },
        );
        act(&mut g, player(who));
        finish(&mut g);
    }
    assert_eq!(g.state.stack.len(), 3);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 18);
    assert_eq!(g.state.players[Q.index()].life, 16);
    assert_eq!(g.object_view(shock).zone, Zone::Exile);
}

#[test]
fn circle_of_flame_burns_only_ground_attackers_even_when_they_attack_a_walker() {
    let mut g = scenario(P);
    put(&mut g, Q, "Circle of Flame", Zone::Battlefield);
    let walker = put(&mut g, Q, "Ajani, Caller of the Pride", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    let [ground, other, flyer, bench] = ["Bear Cub", "Hill Giant", "Air Elemental", "Goblin Piker"]
        .map(|name| put(&mut g, P, name, Zone::Battlefield));
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in [ground, flyer] {
        act(&mut g, Action::Attack { card });
    }
    let defender = g.object_ref(walker);
    act(
        &mut g,
        Action::AttackPlaneswalker {
            card: other,
            defender,
        },
    );
    act(&mut g, Action::FinishAttackers);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(
        [ground, other, flyer, bench].map(|id| g.object_view(id).damage),
        [1, 1, 0, 0]
    );
}

#[test]
fn cone_of_flame_keeps_distinct_damage_slots_when_a_middle_target_disappears() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Cone of Flame", Zone::Hand);
    let [a, b] =
        ["Hill Giant", "Air Elemental"].map(|name| put(&mut g, Q, name, Zone::Battlefield));
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, player(Q));
    reject(&mut g, player(Q));
    act(&mut g, target(a));
    reject(&mut g, target(a));
    reject(&mut g, player(Q));
    act(&mut g, target(b));
    pay(&mut g);
    for remove in [false, true] {
        let mut branch = g.clone();
        if remove {
            branch.move_object(a, Zone::Exile);
        }
        settle(&mut branch);
        assert_eq!(branch.state.players[Q.index()].life, 19);
        if !remove {
            assert_eq!(branch.object_view(a).damage, 2);
        }
        assert_eq!(branch.object_view(b).damage, 3);
    }
}

#[test]
fn forge_devil_damages_its_controller_only_when_a_creature_target_remains_legal() {
    let mut g = scenario(P);
    let devil = put(&mut g, P, "Forge Devil", Zone::Hand);
    let body = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    cast(&mut g, devil, None);
    passes(&mut g);
    reject(&mut g, player(Q));
    let mut lonely = g.clone();
    act(&mut lonely, target(devil));
    settle(&mut lonely);
    assert_eq!(lonely.object_view(devil).zone, Zone::Graveyard);
    assert_eq!(lonely.state.players[P.index()].life, 19);
    act(&mut g, target(body));
    let mut stale = g.clone();
    stale.move_object(body, Zone::Exile);
    settle(&mut stale);
    assert_eq!(stale.state.players[P.index()].life, 20);
    settle(&mut g);
    assert_eq!(g.object_view(body).damage, 1);
    assert_eq!(g.state.players[P.index()].life, 19);
}

#[test]
fn goblin_rabblemaster_requires_its_hasty_token_and_counts_other_goblins_on_resolution() {
    let mut g = scenario(P);
    let leader = put(&mut g, P, "Goblin Rabblemaster", Zone::Battlefield);
    let enforcer = put(&mut g, P, "Krenko's Enforcer", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let red = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let artifact = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
    begin(&mut g, Step::BeginCombat);
    settle(&mut g);
    let token = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(stats(&g, token), (1, 1));
    assert!(g.has_subtype(token, "Goblin") && g.keywords(token).contains(Keywords::HASTE));
    assert_eq!(g.object_view(token).colors, colors::RED);
    passes(&mut g);
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: enforcer });
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: token });
    let mut optional = g.clone();
    act(&mut optional, Action::FinishAttackers);
    assert!(optional.state.stack.is_empty());
    act(&mut g, Action::Attack { card: leader });
    act(&mut g, Action::FinishAttackers);
    let mut removed = g.clone();
    removed.move_object(token, Zone::Exile);
    settle(&mut removed);
    assert_eq!(stats(&removed, leader), (3, 2));
    settle(&mut g);
    assert_eq!(stats(&g, leader), (4, 2));
    passes(&mut g);
    let block = |blocker| Action::Block {
        attacker: enforcer,
        blocker,
    };
    reject(&mut g, block(bear));
    act(&mut g.clone(), block(red));
    act(&mut g, block(artifact));
}

#[test]
fn siege_dragon_destroys_opposing_walls_then_rechecks_walls_before_burning_ground_creatures() {
    let mut g = scenario(P);
    let friendly = put(&mut g, P, "Wall of Wood", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Wall of Fire", Zone::Battlefield);
    let flyer = put(&mut g, Q, "Air Elemental", Zone::Battlefield);
    let ground = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let dragon = resolve(&mut g, "Siege Dragon", None);
    assert!(g.keywords(dragon).contains(Keywords::FLYING));
    assert!(g.on_battlefield(friendly));
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    g.state.objects[dragon as usize].summoning_sick = false;
    let mut blocked = g.clone();
    put(&mut blocked, Q, "Wall of Wood", Zone::Battlefield);
    attack(&mut blocked, &[dragon]);
    assert!(blocked.state.stack.is_empty());
    attack(&mut g, &[dragon]);
    let mut late = g.clone();
    put(&mut late, Q, "Wall of Wood", Zone::Battlefield);
    settle(&mut late);
    assert_eq!(late.object_view(ground).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(ground).damage, 2);
    assert_eq!(g.object_view(flyer).damage, 0);
    assert_eq!(g.object_view(friendly).damage, 0);
}

#[test]
fn might_makes_right_requires_exclusive_greatest_power_then_untaps_and_loans_with_haste() {
    let mut g = scenario(P);
    put(&mut g, P, "Might Makes Right", Zone::Battlefield);
    let friendly = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.state.objects[enemy as usize].tapped = true;
    let mut tied = g.clone();
    tied.add_counter(enemy, CounterKind::PlusOne, 1);
    begin(&mut tied, Step::BeginCombat);
    assert!(tied.state.stack.is_empty() && tied.state.pending == Pending::Priority);
    begin(&mut g, Step::BeginCombat);
    reject(&mut g, target(friendly));
    act(&mut g, target(enemy));
    let mut late = g.clone();
    late.add_counter(enemy, CounterKind::PlusOne, 1);
    settle(&mut late);
    assert_eq!(late.object_view(enemy).controller, Q);
    assert!(late.object_view(enemy).tapped);
    settle(&mut g);
    assert_eq!(g.object_view(enemy).controller, P);
    assert!(!g.object_view(enemy).tapped && g.keywords(enemy).contains(Keywords::HASTE));
    passes(&mut g);
    act(&mut g, Action::Attack { card: enemy });
    act(&mut g, Action::FinishAttackers);
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(g.object_view(enemy).controller, Q);
    assert!(!g.keywords(enemy).contains(Keywords::HASTE));
}

#[test]
fn kaboomist_makes_one_land_mine_before_either_coin_result_and_kurkesh_copies_its_activation() {
    let mut initial = scenario(P);
    let kaboomist = put(&mut initial, P, "Goblin Kaboomist", Zone::Battlefield);
    begin(&mut initial, Step::Upkeep);
    let mut seen = [false; 2];
    for _ in 0..32 {
        let mut g = initial.clone();
        let flip = initial.state.rng.below(2) as usize;
        if std::mem::replace(&mut seen[flip], true) {
            continue;
        }
        settle(&mut g);
        assert_eq!(g.state.rng, initial.state.rng);
        assert_eq!(g.on_battlefield(kaboomist), flip == 1);
        assert_eq!(g.controlled_token_ids(P).count(), 1);
        let mine = g.controlled_token_ids(P).next().unwrap();
        let view = g.object_view(mine);
        assert_eq!(view.name, "Land Mine");
        assert_eq!(view.colors, 0);
        assert_eq!(view.kinds, ARTIFACT_KIND);

        put(&mut g, P, "Kurkesh, Onakke Ancient", Zone::Battlefield);
        let stone = put(&mut g, P, "Mind Stone", Zone::Battlefield);
        choose(
            &mut g,
            |a| matches!(a,Action::TapMana{card}|Action::ActivateMana{card,..} if *card==stone),
        );
        assert!(g.state.stack.is_empty());
        let [a, b, flyer, idle] = ["Hill Giant", "Hill Giant", "Air Elemental", "Bear Cub"]
            .map(|name| put(&mut g, Q, name, Zone::Battlefield));
        // Let Mind Stone's mana and its source record expire together.
        begin(&mut g, Step::End);
        passes(&mut g);
        assert_eq!(g.state.active, Q);
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        attack(&mut g, &[a, b, flyer]);
        act(&mut g, Action::Pass);
        g.state.players[P.index()].mana = [0, 0, 0, 2, 0, 0];
        act(&mut g, activate(mine, 0));
        reject(&mut g, target(flyer));
        reject(&mut g, target(idle));
        act(&mut g, target(a));
        pay(&mut g);
        assert!(!g.on_battlefield(mine));
        assert_eq!(g.state.stack.len(), 2);
        passes(&mut g);
        let mut declined = g.clone();
        act(&mut declined, Action::DeclineResolutionMana);
        settle(&mut declined);
        assert_eq!(declined.object_view(a).damage, 2);
        assert_eq!(declined.object_view(b).damage, 0);
        act(
            &mut g,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 1, 0, 0],
            },
        );
        let retarget = |id| Action::SetStackTarget {
            index: 0,
            target: Target::Card(id),
        };
        reject(&mut g, retarget(flyer));
        act(&mut g, retarget(b));
        act(&mut g, Action::FinishStackTargets);
        assert_eq!(g.state.stack.len(), 2);
        settle(&mut g);
        assert_eq!(
            [a, b, flyer, idle].map(|id| g.object_view(id).damage),
            [2, 2, 0, 0]
        );
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        if seen == [true; 2] {
            break;
        }
    }
    assert_eq!(seen, [true; 2]);
}

#[test]
fn shrapnel_blast_pays_the_artifact_before_a_target_can_go_stale() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Shrapnel Blast", Zone::Hand);
    let wrong = put(&mut g, Q, "Mind Stone", Zone::Battlefield);
    let target_id = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    reject(&mut g, Action::AnnounceCast { card: spell });
    let stone = put(&mut g, P, "Mind Stone", Zone::Battlefield);
    let invalid = cost(&g, wrong);
    let selected = cost(&g, stone);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, target(target_id));
    reject(&mut g, invalid);
    act(&mut g, selected);
    pay(&mut g);
    assert_eq!(g.object_view(stone).zone, Zone::Graveyard);
    let mut invalid = g.clone();
    invalid.move_object(target_id, Zone::Exile);
    settle(&mut invalid);
    assert_eq!(invalid.object_view(stone).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(target_id).damage, 5);
}

#[test]
fn giant_and_chieftain_look_for_land_subtypes_but_can_activate_without_them() {
    let mut g = scenario(P);
    let ape = put(&mut g, P, "Kird Chieftain", Zone::Battlefield);
    let giant = put(&mut g, P, "Nightfire Giant", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, Q, "Cinder Glade", Zone::Battlefield);
    assert_eq!(stats(&g, ape), (3, 3));
    assert_eq!(stats(&g, giant), (4, 3));
    g.change_controller(g.object_ref(land), P);
    assert_eq!(stats(&g, ape), (4, 4));
    assert_eq!(stats(&g, giant), (5, 4));
    g.move_object(land, Zone::Graveyard);
    assert_eq!(stats(&g, ape), (3, 3));
    assert_eq!(stats(&g, giant), (4, 3));
    for (card, mana) in [(ape, [0, 0, 0, 0, 1, 4]), (giant, [0, 0, 0, 1, 0, 4])] {
        g.state.players[P.index()].mana = mana;
        act(&mut g, activate(card, 0));
        act(&mut g, target(enemy));
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    }
    assert_eq!(stats(&g, enemy), (5, 5));
    assert!(g.keywords(enemy).contains(Keywords::TRAMPLE));
    assert_eq!(g.object_view(enemy).damage, 2);
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(stats(&g, enemy), (3, 3));
    assert!(!g.keywords(enemy).contains(Keywords::TRAMPLE));
}

#[test]
fn paragons_buff_only_other_matching_teammates_and_recheck_control_for_the_tap_grant() {
    for (name, ally, ability, mana) in [
        (
            "Paragon of Fierce Defiance",
            "Goblin Assailant",
            Keywords::HASTE,
            [0, 0, 0, 1, 0, 0],
        ),
        (
            "Paragon of Open Graves",
            "Walking Corpse",
            Keywords::DEATHTOUCH,
            [0, 0, 1, 0, 0, 2],
        ),
    ] {
        let mut g = scenario(P);
        let leader = put(&mut g, P, name, Zone::Battlefield);
        let own = put(&mut g, P, ally, Zone::Battlefield);
        let enemy = put(&mut g, Q, ally, Zone::Battlefield);
        let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        for card in [leader, other, enemy] {
            assert_eq!(stats(&g, card), (2, 2));
        }
        assert_eq!(stats(&g, own), (3, 3));
        g.state.players[P.index()].mana = mana;
        act(&mut g, activate(leader, 0));
        for card in [leader, other, enemy] {
            reject(&mut g, target(card));
        }
        act(&mut g, target(own));
        finish(&mut g);
        assert!(g.object_view(leader).tapped);
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        let mut stolen = g.clone();
        stolen.change_controller(stolen.object_ref(own), Q);
        settle(&mut stolen);
        assert_eq!(stats(&stolen, own), (2, 2));
        assert!(!stolen.keywords(own).contains(ability));
        settle(&mut g);
        assert!(g.keywords(own).contains(ability));
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert!(!g.keywords(own).contains(ability));
        assert_eq!(stats(&g, own), (3, 3));
    }
}

#[test]
fn necromancers_stockpile_draws_for_any_discarded_creature_but_only_zombies_leave_a_token() {
    let mut base = scenario(P);
    let stockpile = put(&mut base, P, "Necromancer's Stockpile", Zone::Battlefield);
    let land = put(&mut base, P, "Swamp", Zone::Hand);
    reject(&mut base, activate(stockpile, 0));
    for (name, zombie) in [
        ("Walking Corpse", true),
        ("Universal Automaton", true),
        ("Bear Cub", false),
    ] {
        let mut g = base.clone();
        let card = put(&mut g, P, name, Zone::Hand);
        let invalid = cost(&g, land);
        let selected = cost(&g, card);
        act(&mut g, activate(stockpile, 0));
        reject(&mut g, invalid);
        act(&mut g, selected);
        assert!(g.observe(Q).objects.iter().all(|o| o.id != card));
        pay(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
        assert_eq!(g.controlled_token_ids(P).count(), usize::from(zombie));
        if zombie {
            let token = g.controlled_token_ids(P).next().unwrap();
            assert_eq!(stats(&g, token), (2, 2));
            assert!(g.has_subtype(token, "Zombie") && g.object_view(token).tapped);
            assert_eq!(g.object_view(token).colors, colors::BLACK);
        }
    }
}

#[test]
fn feast_on_the_fallen_targets_only_its_own_creature_after_opposing_life_loss_on_either_turn() {
    for active in [P, Q] {
        let mut g = scenario(active);
        let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        put(&mut g, P, "Feast on the Fallen", Zone::Battlefield);
        let mut none = g.clone();
        begin(&mut none, Step::End);
        passes(&mut none);
        assert_eq!(none.state.step, Step::Upkeep);
        assert!(none.state.stack.is_empty() && none.state.pending == Pending::Priority);
        let shock = put(&mut g, active, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Player(Q)));
        settle(&mut g);
        g.gain_life(Q, 2);
        begin(&mut g, Step::End);
        passes(&mut g);
        assert_eq!(g.state.step, Step::Upkeep);
        reject(&mut g, target(other));
        act(&mut g, target(own));
        settle(&mut g);
        assert_eq!(g.counter_count(own, CounterKind::PlusOne), 1);
        assert_eq!(g.state.players[Q.index()].life, 20);
    }
}

#[test]
fn indulgent_tormentor_offers_the_opponent_a_creature_or_three_life_to_prevent_a_draw() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Indulgent Tormentor", Zone::Battlefield);
    assert!(g.keywords(source).contains(Keywords::FLYING));
    let body = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    begin(&mut g, Step::Upkeep);
    reject(&mut g, player(P));
    act(&mut g, player(Q));
    finish(&mut g);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    for option in [None, Some(0), Some(1)] {
        let mut branch = g.clone();
        if let Some(index) = option {
            act(&mut branch, Action::ChooseResolutionCost { index });
            if index == 0 {
                let choice = cost(&branch, body);
                act(&mut branch, choice);
            }
            act(&mut branch, Action::PayResolutionMana { payment: [0; 6] });
        } else {
            act(&mut branch, Action::DeclineResolutionMana);
        }
        settle(&mut branch);
        assert_eq!(branch.on_battlefield(body), option != Some(0));
        assert_eq!(
            branch.state.players[Q.index()].life,
            if option == Some(1) { 17 } else { 20 }
        );
        assert_eq!(branch.hand_count(P), usize::from(option.is_none()));
    }
}

fn black_convoke(g: &mut Game, spell: CardId, recipient: Action, black: u32) {
    let donor = put(g, P, "Walking Corpse", Zone::Battlefield);
    g.state.players[P.index()].mana = [0, 0, black, 0, 0, 4];
    act(g, Action::AnnounceCast { card: spell });
    act(g, recipient);
    act(g, Action::BeginConvoke);
    let object = g.object_ref(donor);
    act(
        g,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Black,
        },
    );
    pay(g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert!(g.object_view(donor).tapped);
}

#[test]
fn endless_obedience_convokes_one_black_pip_and_takes_a_creature_from_either_graveyard() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, "Endless Obedience", Zone::Hand);
        let body = put(&mut g, owner, "Hill Giant", Zone::Graveyard);
        black_convoke(&mut g, spell, target(body), 1);
        let mut stale = g.clone();
        stale.move_object(body, Zone::Hand);
        stale.move_object(body, Zone::Graveyard);
        settle(&mut stale);
        assert_eq!(stale.object_view(body).zone, Zone::Graveyard);
        settle(&mut g);
        assert!(g.on_battlefield(body));
        assert_eq!(g.object_view(body).controller, P);
        assert_eq!(g.object_view(body).owner, owner);
    }
}

#[test]
fn stain_the_mind_names_nonland_after_convoke_and_can_leave_a_match_in_the_library() {
    use rustmage_core::CardName;
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Stain the Mind", Zone::Hand);
    let matches =
        [Zone::Hand, Zone::Graveyard, Zone::Library].map(|zone| put(&mut g, Q, "Shock", zone));
    let private = put(&mut g, Q, "Bear Cub", Zone::Hand);
    let own = put(&mut g, P, "Shock", Zone::Graveyard);
    black_convoke(&mut g, spell, player(Q), 0);
    passes(&mut g);
    let name = |value| Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(CardName::from_name(value).unwrap()),
    };
    reject(&mut g, name("Forest"));
    act(&mut g, name("Shock"));
    assert!(g.observe(Q).effect_choice.is_none());
    for card in [own, private] {
        let object = g.object_ref(card);
        reject(&mut g, Action::SelectResolutionExile { object });
    }
    let rng = g.state.rng;
    for &card in &matches[..2] {
        let object = g.object_ref(card);
        act(&mut g, Action::SelectResolutionExile { object });
    }
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert_ne!(g.state.rng, rng);
    assert_eq!(
        matches.map(|id| g.object_view(id).zone),
        [Zone::Exile, Zone::Exile, Zone::Library]
    );
    assert_eq!(g.object_view(own).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(Q), 1);
    assert!(g.observe(P).objects.iter().all(|o| o.id != private));
}

#[test]
fn liliana_plus_one_lets_the_target_discard_and_waste_not_distinguishes_three_card_types() {
    let mut initial = scenario(P);
    let source = resolve(&mut initial, "Liliana Vess", None);
    assert_eq!(initial.counter_count(source, CounterKind::Loyalty), 5);
    put(&mut initial, P, "Waste Not", Zone::Battlefield);
    let before = initial.state.players[P.index()].mana[2];
    for (who, name, tokens, mana, draw) in [
        (Q, "Hill Giant", 1, 0, 0),
        (Q, "Swamp", 0, 2, 0),
        (Q, "Shock", 0, 0, 1),
        (P, "Shock", 0, 0, 0),
    ] {
        let mut g = initial.clone();
        let chosen = put(&mut g, who, name, Zone::Hand);
        let kept = put(&mut g, who, "Plains", Zone::Hand);
        act(&mut g, activate(source, 0));
        act(&mut g, player(who));
        finish(&mut g);
        assert_eq!(g.counter_count(source, CounterKind::Loyalty), 6);
        passes(&mut g);
        assert_eq!(g.actor(), Some(who));
        act(&mut g, Action::Discard { card: chosen });
        settle(&mut g);
        assert_eq!(g.object_view(chosen).zone, Zone::Graveyard);
        assert_eq!(g.object_view(kept).zone, Zone::Hand);
        assert_eq!(g.state.players[P.index()].mana[2], before + mana);
        assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, draw);
        assert_eq!(g.controlled_token_ids(P).count(), tokens);
        if tokens == 1 {
            let token = g.controlled_token_ids(P).next().unwrap();
            assert_eq!(stats(&g, token), (2, 2));
            assert!(g.has_subtype(token, "Zombie") && !g.object_view(token).tapped);
            assert_eq!(g.object_view(token).colors, colors::BLACK);
        }
    }
}

#[test]
fn liliana_tutors_privately_to_the_top_or_returns_creatures_from_every_graveyard() {
    let mut g = scenario(P);
    let source = resolve(&mut g, "Liliana Vess", None);
    let selected = put(&mut g, P, "Shock", Zone::Library);
    put(&mut g, P, "Swamp", Zone::Library);
    reject(&mut g, activate(source, 2));
    let mut tutor = g.clone();
    act(&mut tutor, activate(source, 1));
    finish(&mut tutor);
    assert_eq!(tutor.counter_count(source, CounterKind::Loyalty), 3);
    passes(&mut tutor);
    reject(&mut tutor, Action::FinishSearch);
    let rng = tutor.state.rng;
    act(&mut tutor, Action::ChooseSearch { card: selected });
    if tutor.legal_actions().contains(&Action::FinishSearch) {
        act(&mut tutor, Action::FinishSearch);
    }
    settle(&mut tutor);
    assert_ne!(tutor.state.rng, rng);
    assert_eq!(
        tutor.state.players[P.index()].library.last(),
        Some(&selected)
    );
    assert!(tutor.observe(Q).objects.iter().all(|o| o.id != selected));
    assert!(tutor.observe(Q).known_library_top[P.index()].is_none());

    g.add_counter(source, CounterKind::Loyalty, 3);
    let creatures = [P, Q].map(|owner| put(&mut g, owner, "Bear Cub", Zone::Graveyard));
    let spell = put(&mut g, Q, "Shock", Zone::Graveyard);
    act(&mut g, activate(source, 2));
    finish(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    settle(&mut g);
    for id in creatures {
        assert!(g.on_battlefield(id));
        assert_eq!(g.object_view(id).controller, P);
    }
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn soul_of_innistrad_pays_from_either_zone_and_recovers_up_to_three_exact_creature_cards() {
    for (zone, ability) in [(Zone::Battlefield, 0), (Zone::Graveyard, 1)] {
        let mut g = scenario(P);
        let source = put(&mut g, P, "Soul of Innistrad", zone);
        if zone == Zone::Battlefield {
            assert!(g.keywords(source).contains(Keywords::DEATHTOUCH));
        }
        let [a, b, c] = ["Hill Giant", "Bear Cub", "Grizzly Bears"]
            .map(|name| put(&mut g, P, name, Zone::Graveyard));
        let own_spell = put(&mut g, P, "Shock", Zone::Graveyard);
        let opposing = put(&mut g, Q, "Hill Giant", Zone::Graveyard);
        g.state.players[P.index()].mana = [0, 0, 2, 0, 0, 3];
        reject(&mut g, activate(source, 1 - ability));
        act(&mut g, activate(source, ability));
        let mut none = g.clone();
        finish(&mut none);
        settle(&mut none);
        assert_eq!(none.hand_count(P), 0);
        if zone == Zone::Graveyard {
            let mut self_only = g.clone();
            act(&mut self_only, target(source));
            finish(&mut self_only);
            settle(&mut self_only);
            assert_eq!(self_only.object_view(source).zone, Zone::Exile);
            assert_eq!(self_only.hand_count(P), 0);
        }
        for illegal in [own_spell, opposing] {
            reject(&mut g, target(illegal));
        }
        act(&mut g, target(a));
        reject(&mut g, target(a));
        act(&mut g, target(b));
        act(&mut g, target(c));
        finish(&mut g);
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        assert_eq!(
            g.object_view(source).zone,
            if zone == Zone::Graveyard {
                Zone::Exile
            } else {
                zone
            }
        );
        g.move_object(b, Zone::Exile);
        g.move_object(b, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(
            [a, b, c].map(|id| g.object_view(id).zone),
            [Zone::Hand, Zone::Graveyard, Zone::Hand]
        );
    }
}

#[test]
fn soul_of_shandalar_can_omit_a_creature_and_rechecks_its_controller_for_both_activations() {
    for (zone, ability) in [(Zone::Battlefield, 0), (Zone::Graveyard, 1)] {
        let mut g = scenario(P);
        let source = put(&mut g, P, "Soul of Shandalar", zone);
        if zone == Zone::Battlefield {
            assert!(g.keywords(source).contains(Keywords::FIRST_STRIKE));
        }
        let wrong = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let body = put(&mut g, Q, "Air Elemental", Zone::Battlefield);
        g.state.players[P.index()].mana = [0, 0, 0, 2, 0, 3];
        reject(&mut g, activate(source, 1 - ability));
        act(&mut g, activate(source, ability));
        act(&mut g, player(Q));
        reject(&mut g, target(wrong));
        let mut omit = g.clone();
        finish(&mut omit);
        settle(&mut omit);
        assert_eq!(omit.state.players[Q.index()].life, 17);
        assert_eq!(omit.object_view(body).damage, 0);
        act(&mut g, target(body));
        finish(&mut g);
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        assert_eq!(
            g.object_view(source).zone,
            if zone == Zone::Graveyard {
                Zone::Exile
            } else {
                zone
            }
        );
        let mut stolen = g.clone();
        stolen.change_controller(stolen.object_ref(body), P);
        settle(&mut stolen);
        assert_eq!(stolen.state.players[Q.index()].life, 17);
        assert_eq!(stolen.object_view(body).damage, 0);
        settle(&mut g);
        assert_eq!(g.state.players[Q.index()].life, 17);
        assert_eq!(g.object_view(body).damage, 3);
    }
}
