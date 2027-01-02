//! Printed storage, artifact, combat, and spell effects from Fate Reforged.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const PLUS: CounterKind = CounterKind::PlusOne;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn begin(g: &mut Game, step: Step) {
    g.begin_step(step);
    g.prepare_triggers();
}

fn combat(g: &mut Game) {
    begin(g, Step::BeginCombat);
    passes(g);
    assert_eq!(g.state.pending, Pending::Attackers);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn finish(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn activate(g: &mut Game, card: CardId, ability: u16, targets: &[CardId]) {
    act(g, activation(card, ability));
    for &id in targets {
        act(g, target(id));
    }
    finish(g);
    pay(g);
}

fn optional(g: &mut Game, accept: bool) {
    act(g, Action::ChooseOptional { accept });
    settle(g);
}

fn pick(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    act(g, Action::ChooseEffectObject { object });
}

#[test]
fn crucible_saves_colorless_or_spends_counters_on_dragon_spells_and_abilities() {
    let mut g = scenario(P);
    let land = put(
        &mut g,
        P,
        "Crucible of the Spirit Dragon",
        Zone::Battlefield,
    );
    g.state.players[0].mana = [0; 6];
    let produce = |ability, n, production| Action::ActivateMana {
        card: land,
        ability,
        production,
        payment: [0; 6],
        counter_payment: Counters::of(CounterKind::Storage, n),
    };
    let mut colorless = g.clone();
    act(&mut colorless, produce(0, 0, [0, 0, 0, 0, 0, 1]));
    assert_eq!(colorless.state.players[0].mana, [0, 0, 0, 0, 0, 1]);
    reject(&mut g, activation(land, 1));
    g.state.players[0].mana[5] = 1;
    activate(&mut g, land, 1, &[]);
    assert!(g.object_view(land).tapped);
    assert_eq!(g.counter_count(land, CounterKind::Storage), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(land, CounterKind::Storage), 1);
    g.state.objects[land as usize].tapped = false;
    g.add_counter(land, CounterKind::Storage, 3);
    let spell = put(&mut g, P, "Sprite Dragon", Zone::Hand);
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    let dragon = put(&mut g, P, "Shivan Dragon", Zone::Battlefield);
    let other = put(&mut g, P, "Lightning Berserker", Zone::Battlefield);
    reject(&mut g, produce(2, 5, [0, 1, 0, 4, 0, 0]));
    reject(&mut g, produce(2, 3, [0, 1, 0, 1, 0, 1]));
    let mut nested = g.clone();
    act(&mut nested, Action::AnnounceCast { card: spell });
    act(
        &mut nested,
        Action::AnnounceMana {
            card: land,
            ability: 2,
            counter_payment: Counters::default(),
            production: [0; 6],
        },
    );
    let range = nested.source_counter_choice().unwrap();
    assert_eq!((range.minimum, range.maximum), (2, 4));
    act(&mut nested, Action::ChooseSourceCounterAmount { amount: 2 });
    if !nested.object_view(land).tapped {
        pay(&mut nested);
    }
    act(
        &mut nested,
        Action::ChooseMana {
            production: [0, 1, 0, 1, 0, 0],
        },
    );
    pay(&mut nested);
    settle(&mut nested);
    assert!(nested.on_battlefield(spell));
    assert_eq!(nested.counter_count(land, CounterKind::Storage), 2);
    act(&mut g, produce(2, 3, [0, 1, 0, 2, 0, 0]));
    assert_eq!(g.counter_count(land, CounterKind::Storage), 1);
    assert!(g.state.stack.is_empty());
    reject(&mut g, Action::AnnounceCast { card: shock });
    reject(&mut g, activation(other, 0));
    announce(&mut g, spell, &[]);
    settle(&mut g);
    activate(&mut g, dragon, 0, &[]);
    settle(&mut g);
    assert_eq!(stats(&g, dragon), (6, 5));
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn boom_keg_sacrifices_itself_on_its_own_upkeep_and_triggers_on_any_graveyard_trip() {
    let mut g = scenario(P);
    let keg = put(&mut g, P, "Goblin Boom Keg", Zone::Battlefield);
    let bear = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let mut exile = g.clone();
    exile.move_object(keg, Zone::Exile);
    exile.prepare_triggers();
    assert!(exile.state.stack.is_empty());
    assert_eq!(exile.state.pending, Pending::Priority);
    let mut destroyed = g.clone();
    let shatter = put(&mut destroyed, P, "Shatter", Zone::Hand);
    cast(&mut destroyed, shatter, Some(Target::Card(keg)));
    passes(&mut destroyed);
    act(&mut destroyed, target(bear));
    finish(&mut destroyed);
    settle(&mut destroyed);
    assert_eq!(destroyed.object_view(bear).zone, Zone::Graveyard);
    g.state.active = Q;
    begin(&mut g, Step::Upkeep);
    assert!(g.state.stack.is_empty());
    g.state.active = P;
    begin(&mut g, Step::Upkeep);
    assert_eq!(g.state.stack.len(), 1);
    passes(&mut g);
    assert_eq!(g.object_view(keg).zone, Zone::Graveyard);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    finish(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 17);
}

#[test]
fn blade_equips_for_four_and_can_follow_only_the_exact_legendary_entrant() {
    let mut g = scenario(P);
    let blade = put(&mut g, P, "Hero's Blade", Zone::Battlefield);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Hand);
    let legend = put(&mut g, P, "Zurgo Bellstriker", Zone::Hand);
    cast(&mut g, bear, None);
    settle(&mut g);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    reject(&mut g, activation(blade, 0));
    g.state.players[0].mana[5] = 4;
    activate(&mut g, blade, 0, &[bear]);
    settle(&mut g);
    assert_eq!(stats(&g, bear), (5, 4));
    assert_eq!(g.state.players[0].mana, [0; 6]);
    g.state.players[0].mana = [8; 6];
    cast(&mut g, legend, None);
    passes(&mut g);
    let mut gone = g.clone();
    gone.move_object(legend, Zone::Exile);
    gone.move_object(legend, Zone::Battlefield);
    passes(&mut gone);
    if gone
        .legal_actions()
        .contains(&Action::ChooseOptional { accept: true })
    {
        optional(&mut gone, true);
    }
    assert_eq!(
        gone.object_view(blade).attached_to,
        Some(gone.object_ref(bear))
    );
    passes(&mut g);
    let mut decline = g.clone();
    optional(&mut decline, false);
    assert_eq!(stats(&decline, bear), (5, 4));
    let original = stats(&g, legend);
    optional(&mut g, true);
    assert_eq!(stats(&g, bear), (2, 2));
    assert_eq!(stats(&g, legend), (original.0 + 3, original.1 + 2));
    assert_eq!(g.object_view(blade).attached_to, Some(g.object_ref(legend)));
}

#[test]
fn retainers_check_only_prior_spells_cast_by_their_caster() {
    let mut g = scenario(P);
    let creature = put(&mut g, P, "Hewed Stone Retainers", Zone::Hand);
    let forbidden = Action::AnnounceCast { card: creature };
    reject(&mut g, forbidden.clone());
    let shock = put(&mut g, Q, "Shock", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, shock, Some(Target::Player(P)));
    settle(&mut g);
    reject(&mut g, forbidden);
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(Q)));
    settle(&mut g);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    cast(&mut g, creature, None);
    settle(&mut g);
    assert_eq!(stats(&g, creature), (4, 4));
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn pilgrim_assigns_lethal_before_trampling_over_in_first_strike() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Pilgrim of the Fires", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    assert_eq!(stats(&g, attacker), (6, 4));
    assert!(
        g.keywords(attacker)
            .contains(Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE))
    );
    combat(&mut g);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    let target = Target::Card(blocker);
    reject(&mut g, Action::AssignDamage { target, amount: 2 });
    act(&mut g, Action::AssignDamage { target, amount: 3 });
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(g.object_view(attacker).damage, 0);
    assert_eq!(g.state.players[1].life, 17);
}

#[test]
fn scroll_counts_noncreature_casts_then_uses_live_or_last_known_lore() {
    let mut g = scenario(P);
    let scroll = put(&mut g, P, "Scroll of the Masters", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Hand);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    cast(&mut g, bear, None);
    settle(&mut g);
    assert_eq!(g.counter_count(scroll, CounterKind::Lore), 0);
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(Q)));
    passes(&mut g);
    assert_eq!(g.counter_count(scroll, CounterKind::Lore), 1);
    assert_eq!(g.state.players[1].life, 20);
    settle(&mut g);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    act(&mut g, activation(scroll, 0));
    reject(&mut g, target(enemy));
    act(&mut g, target(bear));
    finish(&mut g);
    pay(&mut g);
    assert!(g.object_view(scroll).tapped);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    g.add_counter(scroll, CounterKind::Lore, 2);
    for remove in [true, false] {
        let mut branch = g.clone();
        if remove {
            branch.move_object(scroll, Zone::Graveyard);
        }
        settle(&mut branch);
        assert_eq!(stats(&branch, bear), (5, 5));
        branch.finish_cleanup();
        assert_eq!(stats(&branch, bear), (2, 2));
    }
}

#[test]
fn construct_requires_one_of_its_controllers_colored_permanents_if_possible() {
    let mut g = scenario(P);
    let construct = put(&mut g, P, "Ugin's Construct", Zone::Hand);
    let own = put(&mut g, P, "Mind Stone", Zone::Battlefield);
    let theirs = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let mut empty = g.clone();
    cast(&mut empty, construct, None);
    settle(&mut empty);
    assert_eq!(stats(&empty, construct), (4, 5));
    assert!(empty.on_battlefield(own));
    let creature = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let enchantment = put(&mut g, P, "Glorious Anthem", Zone::Battlefield);
    cast(&mut g, construct, None);
    passes(&mut g);
    passes(&mut g);
    for id in [own, theirs, construct] {
        let object = g.object_ref(id);
        reject(&mut g, Action::Sacrifice { object });
    }
    let object = g.object_ref(enchantment);
    act(&mut g, Action::Sacrifice { object });
    settle(&mut g);
    assert_eq!(g.object_view(enchantment).zone, Zone::Graveyard);
    assert!(g.on_battlefield(creature));
    assert!(g.on_battlefield(construct));
}

#[test]
fn advantage_leaves_the_sacrifice_to_the_chosen_player_then_bolsters_only_its_caster() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Abzan Advantage", Zone::Hand);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let friendly = put(&mut g, P, "Mind Stone", Zone::Battlefield);
    let rival = put(&mut g, Q, "Goblin Piker", Zone::Battlefield);
    let mut empty = g.clone();
    cast(&mut empty, spell, Some(Target::Player(P)));
    settle(&mut empty);
    assert_eq!(empty.counter_count(bear, PLUS), 1);
    let one = put(&mut g, Q, "Glorious Anthem", Zone::Battlefield);
    let two = put(&mut g, Q, "Glorious Anthem", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Player(Q)));
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    for card in [rival, bear, friendly] {
        let object = g.object_ref(card);
        reject(&mut g, Action::Sacrifice { object });
    }
    let object = g.object_ref(two);
    act(&mut g, Action::Sacrifice { object });
    settle(&mut g);
    assert!(g.on_battlefield(one));
    assert_eq!(g.object_view(two).zone, Zone::Graveyard);
    assert_eq!(g.counter_count(bear, PLUS), 1);
    assert_eq!(g.counter_count(rival, PLUS), 0);
}

#[test]
fn skycaptain_and_reward_bolster_two_with_no_target_and_only_reward_gains_life() {
    for death in [true, false] {
        let mut g = scenario(P);
        let first = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let second = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let bigger = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let small = put(&mut g, Q, "Goblin Piker", Zone::Battlefield);
        if death {
            let captain = put(&mut g, P, "Abzan Skycaptain", Zone::Battlefield);
            assert!(g.keywords(captain).contains(Keywords::FLYING));
            let shock = put(&mut g, P, "Shock", Zone::Hand);
            cast(&mut g, shock, Some(Target::Card(captain)));
            passes(&mut g);
            assert_eq!(g.object_view(captain).zone, Zone::Graveyard);
        } else {
            let reward = put(&mut g, P, "Honor's Reward", Zone::Hand);
            cast(&mut g, reward, None);
        }
        passes(&mut g);
        assert_eq!(g.state.players[0].life, if death { 20 } else { 24 });
        for id in [bigger, small] {
            let object = g.object_ref(id);
            reject(&mut g, Action::ChooseEffectObject { object });
        }
        pick(&mut g, second);
        settle(&mut g);
        assert_eq!(g.counter_count(second, PLUS), 2);
        assert_eq!(g.counter_count(first, PLUS), 0);
        assert_eq!(
            g.state.objects[second as usize].turn_history.targeted_by(),
            0
        );
    }
}

#[test]
fn daghatar_pays_all_three_hybrid_pairs_to_move_one_counter_between_distinct_creatures() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Daghatar the Adamant", Zone::Hand);
    let recipient = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    cast(&mut g, source, None);
    settle(&mut g);
    assert_eq!(g.counter_count(source, PLUS), 4);
    assert!(g.keywords(source).contains(Keywords::VIGILANCE));
    g.state.players[0].mana = [0, 0, 0, 0, 1, 2];
    reject(&mut g, activation(source, 0));
    for black in 0..=2 {
        let mut paid = g.clone();
        paid.state.players[0].mana = [0, 0, black, 0, 2 - black, 1];
        act(&mut paid, activation(source, 0));
        act(
            &mut paid,
            Action::ChooseActivationCost {
                cost: 2 - black as u16,
            },
        );
        act(&mut paid, target(source));
        reject(&mut paid, target(source));
        act(&mut paid, target(recipient));
        finish(&mut paid);
        pay(&mut paid);
        assert_eq!(paid.state.players[0].mana, [0; 6]);
        let mut stale = paid.clone();
        stale.move_object(recipient, Zone::Exile);
        stale.move_object(recipient, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(stale.counter_count(source, PLUS), 4);
        assert_eq!(stale.counter_count(recipient, PLUS), 0);
        settle(&mut paid);
        assert_eq!(paid.counter_count(source, PLUS), 3);
        assert_eq!(paid.counter_count(recipient, PLUS), 1);
    }
    g.state.players[0].mana = [8; 6];
    act(&mut g, activation(source, 0));
    act(&mut g, Action::ChooseActivationCost { cost: 0 });
    act(&mut g, target(recipient));
    act(&mut g, target(source));
    finish(&mut g);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(source, PLUS), 4);
}

#[test]
fn dragonscale_general_counts_tapped_friendly_creatures_as_the_end_step_trigger_resolves() {
    let mut g = scenario(P);
    let general = put(&mut g, P, "Dragonscale General", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Goblin Piker", Zone::Battlefield);
    for id in [land, enemy] {
        g.state.objects[id as usize].tapped = true;
    }
    let mut other = g.clone();
    other.state.active = Q;
    begin(&mut other, Step::End);
    assert!(other.state.stack.is_empty());
    begin(&mut g, Step::End);
    assert_eq!(g.state.stack.len(), 1);
    let mut zero = g.clone();
    settle(&mut zero);
    assert_eq!(zero.counter_count(bear, PLUS), 0);
    for id in [general, bear] {
        g.state.objects[id as usize].tapped = true;
    }
    settle(&mut g);
    assert_eq!(g.counter_count(bear, PLUS), 2);
    assert_eq!(g.counter_count(general, PLUS), 0);
}

#[test]
fn elite_scaleguard_bolsters_on_entry_and_taps_for_the_countered_attacker() {
    let mut g = scenario(P);
    let small = put(&mut g, P, "Goblin Piker", Zone::Battlefield);
    let other = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    g.add_counter(other, CounterKind::Charge, 1);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let source = put(&mut g, P, "Elite Scaleguard", Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    assert_eq!(g.counter_count(small, PLUS), 2);
    combat(&mut g);
    for card in [small, other] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    reject(&mut g, target(other));
    act(&mut g, target(foe));
    finish(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(
        g.state.stack[0].event_object.as_ref().unwrap().object,
        g.object_ref(small)
    );
    settle(&mut g);
    assert!(g.object_view(foe).tapped);
}

#[test]
fn barricade_flashes_in_and_may_return_another_controlled_creature_to_its_owner() {
    let mut g = scenario(P);
    let wall = put(&mut g, P, "Jeskai Barricade", Zone::Hand);
    let stolen = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    g.change_controller(g.object_ref(stolen), P);
    g.state.active = Q;
    g.state.step = Step::Upkeep;
    cast(&mut g, wall, None);
    passes(&mut g);
    assert!(
        g.keywords(wall)
            .contains(Keywords::DEFENDER.union(Keywords::FLASH))
    );
    reject(&mut g, target(wall));
    reject(&mut g, target(other));
    act(&mut g, target(stolen));
    finish(&mut g);
    passes(&mut g);
    let mut decline = g.clone();
    optional(&mut decline, false);
    assert!(decline.on_battlefield(stolen));
    optional(&mut g, true);
    assert_eq!(g.object_view(stolen).zone, Zone::Hand);
    assert_eq!(g.object_view(stolen).owner, Q);
    assert!(g.on_battlefield(wall));
}

#[test]
fn woe_reaper_triggers_for_itself_and_a_warrior_and_gains_only_on_actual_exile() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let rival = put(&mut g, Q, "Hill Giant", Zone::Graveyard);
    let instant = put(&mut g, Q, "Shock", Zone::Graveyard);
    let reaper = put(&mut g, P, "Mardu Woe-Reaper", Zone::Hand);
    let warrior = put(&mut g, P, "Battle Brawler", Zone::Hand);
    for (card, victim) in [(reaper, rival), (warrior, own)] {
        cast(&mut g, card, None);
        passes(&mut g);
        reject(&mut g, target(instant));
        act(&mut g, target(victim));
        finish(&mut g);
        let life = g.state.players[0].life;
        let mut stale = g.clone();
        stale.move_object(victim, Zone::Hand);
        settle(&mut stale);
        assert_eq!(stale.state.players[0].life, life);
        passes(&mut g);
        let mut decline = g.clone();
        optional(&mut decline, false);
        assert_eq!(decline.object_view(victim).zone, Zone::Graveyard);
        assert_eq!(decline.state.players[0].life, life);
        optional(&mut g, true);
        assert_eq!(g.object_view(victim).zone, Zone::Exile);
        assert_eq!(g.state.players[0].life, life + 1);
    }
    put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Hand);
    cast(&mut g, bear, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
}

#[test]
fn vanguard_dashes_for_three_attacks_and_returns_only_when_dashed() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Alesha's Vanguard", Zone::Hand);
    let mut ordinary = g.clone();
    cast(&mut ordinary, card, None);
    settle(&mut ordinary);
    assert_eq!(stats(&ordinary, card), (3, 3));
    assert!(!ordinary.keywords(card).contains(Keywords::HASTE));
    assert!(ordinary.observe(P).delayed_returns.is_empty());
    g.state.players[0].mana = [0, 0, 1, 0, 0, 2];
    reject(&mut g, Action::AnnounceCast { card });
    let object = g.object_ref(card);
    act(
        &mut g,
        Action::AnnounceDash {
            object,
            face: CastFace::Normal,
            origin: PaidCastOrigin::Ordinary,
            flash_surcharge: false,
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(g.keywords(card).contains(Keywords::HASTE));
    combat(&mut g);
    act(&mut g, Action::Attack { card });
    act(&mut g, Action::FinishAttackers);
    for _ in 0..24 {
        if g.state.step == Step::End {
            break;
        }
        choose(&mut g, |action| {
            matches!(action, Action::Pass | Action::FinishBlockers)
        });
    }
    assert_eq!(g.state.step, Step::End);
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Hand);
    assert_eq!(g.state.players[1].life, 17);
}

#[test]
fn brawler_checks_either_friendly_color_without_double_counting_both() {
    let mut g = scenario(P);
    let orc = put(&mut g, P, "Battle Brawler", Zone::Battlefield);
    put(&mut g, Q, "Goblin Piker", Zone::Battlefield);
    let check = |g: &Game, active| {
        assert_eq!(stats(g, orc), if active { (3, 2) } else { (2, 2) });
        assert_eq!(g.keywords(orc).contains(Keywords::FIRST_STRIKE), active);
    };
    check(&g, false);
    let red = put(&mut g, P, "Goblin Piker", Zone::Battlefield);
    check(&g, true);
    let white = put(&mut g, P, "Jeskai Barricade", Zone::Battlefield);
    check(&g, true);
    g.move_object(red, Zone::Graveyard);
    check(&g, true);
    g.change_controller(g.object_ref(white), Q);
    check(&g, false);
}

#[test]
fn enforcers_require_both_spell_types_in_their_own_graveyard() {
    let mut g = scenario(P);
    let monk = put(&mut g, P, "Bloodfire Enforcers", Zone::Battlefield);
    let both = Keywords::TRAMPLE.union(Keywords::FIRST_STRIKE);
    put(&mut g, P, "Shock", Zone::Graveyard);
    put(&mut g, P, "Giant Growth", Zone::Graveyard);
    put(&mut g, Q, "Divination", Zone::Graveyard);
    assert!(!g.keywords(monk).intersects(both));
    let spell = put(&mut g, P, "Divination", Zone::Graveyard);
    assert!(g.keywords(monk).contains(both));
    g.move_object(spell, Zone::Exile);
    assert!(!g.keywords(monk).intersects(both));
}

#[test]
fn break_through_rechecks_power_then_keeps_haste_and_evasion_after_growth() {
    let mut g = scenario(P);
    let line = put(&mut g, P, "Break Through the Line", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Hand);
    let giant = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let rival = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    cast(&mut g, bear, None);
    settle(&mut g);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    act(&mut g, activation(line, 0));
    reject(&mut g, target(giant));
    assert!(g.legal_actions().contains(&target(rival)));
    act(&mut g, target(bear));
    finish(&mut g);
    pay(&mut g);
    let mut stale = g.clone();
    stale.add_counter(bear, PLUS, 1);
    settle(&mut stale);
    assert!(!stale.keywords(bear).contains(Keywords::HASTE));
    settle(&mut g);
    g.add_counter(bear, PLUS, 1);
    assert!(g.keywords(bear).contains(Keywords::HASTE));
    combat(&mut g);
    act(&mut g, Action::Attack { card: bear });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    reject(
        &mut g,
        Action::Block {
            blocker: giant,
            attacker: bear,
        },
    );
    g.finish_cleanup();
    assert!(!g.keywords(bear).contains(Keywords::HASTE));
}

#[test]
fn crux_destroys_only_the_selected_creature_group_on_both_sides() {
    for mode in [0, 1] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, "Crux of Fate", Zone::Hand);
        let artifact = put(&mut g, P, "Mind Stone", Zone::Battlefield);
        let groups = [P, Q].map(|owner| {
            [
                put(&mut g, owner, "Shivan Dragon", Zone::Battlefield),
                put(&mut g, owner, "Hill Giant", Zone::Battlefield),
            ]
        });
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, Action::ChooseMode { mode });
        pay(&mut g);
        settle(&mut g);
        for creatures in groups {
            for (index, id) in creatures.into_iter().enumerate() {
                assert_eq!(
                    g.object_view(id).zone,
                    if index == mode as usize {
                        Zone::Graveyard
                    } else {
                        Zone::Battlefield
                    }
                );
            }
        }
        assert!(g.on_battlefield(artifact));
    }
}

#[test]
fn diplomacy_discards_a_chosen_nonland_and_checks_for_a_warrior_at_resolution() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Diplomacy of the Wastes", Zone::Hand);
    let land = put(&mut g, Q, "Forest", Zone::Hand);
    let other = put(&mut g, Q, "Mardu Woe-Reaper", Zone::Battlefield);
    let own = put(&mut g, P, "Battle Brawler", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    finish(&mut g);
    pay(&mut g);
    let mut empty = g.clone();
    settle(&mut empty);
    assert_eq!(empty.state.players[1].life, 18);
    let creature = put(&mut g, Q, "Hill Giant", Zone::Hand);
    let shock = put(&mut g, Q, "Shock", Zone::Hand);
    for warrior in [true, false] {
        let mut branch = g.clone();
        if !warrior {
            branch.move_object(own, Zone::Graveyard);
        }
        passes(&mut branch);
        assert_eq!(branch.actor(), Some(P));
        let view = branch.observe(P);
        for id in [land, shock, creature] {
            assert!(view.known_hand.contains(&branch.object_ref(id)));
        }
        for id in [land, other] {
            let object = branch.object_ref(id);
            reject(&mut branch, Action::ChooseRevealedDiscard { object });
        }
        let object = branch.object_ref(creature);
        act(&mut branch, Action::ChooseRevealedDiscard { object });
        settle(&mut branch);
        assert_eq!(branch.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(shock).zone, Zone::Hand);
        assert_eq!(branch.state.players[1].life, if warrior { 18 } else { 20 });
    }
}

#[test]
fn awakening_returns_its_own_creature_card_and_adds_counters_only_to_a_returned_dragon() {
    for (name, counters) in [("Shivan Dragon", 2), ("Bear Cub", 0)] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, "Fearsome Awakening", Zone::Hand);
        let creature = put(&mut g, P, name, Zone::Graveyard);
        let theirs = put(&mut g, Q, name, Zone::Graveyard);
        let instant = put(&mut g, P, "Shock", Zone::Graveyard);
        act(&mut g, Action::AnnounceCast { card: spell });
        reject(&mut g, target(theirs));
        reject(&mut g, target(instant));
        act(&mut g, target(creature));
        finish(&mut g);
        pay(&mut g);
        let mut gone = g.clone();
        gone.move_object(creature, Zone::Exile);
        settle(&mut gone);
        assert_eq!(gone.object_view(creature).zone, Zone::Exile);
        settle(&mut g);
        assert!(g.on_battlefield(creature));
        assert_eq!(g.counter_count(creature, PLUS), counters);
    }
}

#[test]
fn invocation_manifests_exactly_the_private_top_card_then_keeps_its_counters_on_turn_up() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Fierce Invocation", Zone::Hand);
    let next = put(&mut g, P, "Forest", Zone::Library);
    let top = put(&mut g, P, "Hill Giant", Zone::Library);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.object_view(next).zone, Zone::Library);
    assert_eq!(g.observe(Q).face_down_permanents[0].underlying, None);
    assert_eq!(
        g.observe(P).face_down_permanents[0].underlying,
        Card::from_name("Hill Giant")
    );
    assert_eq!(stats(&g, top), (4, 4));
    let object = g.object_ref(top);
    act(
        &mut g,
        Action::BeginFaceUp {
            object,
            cost: ManaCost::with_symbols(3, &[ChoiceColor::Red]),
        },
    );
    choose(&mut g, |action| matches!(action, Action::PayFaceUp { .. }));
    assert_eq!(g.object_ref(top), object);
    assert_eq!(g.counter_count(top, PLUS), 2);
    assert_eq!(stats(&g, top), (5, 5));
}

#[test]
fn friendly_fire_reveals_one_card_and_hits_both_the_creature_and_its_current_controller() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Friendly Fire", Zone::Hand);
    let creature = put(&mut g, P, "Colossal Dreadmaw", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Card(creature)));
    let mut empty = g.clone();
    settle(&mut empty);
    assert_eq!(empty.object_view(creature).damage, 0);
    g.change_controller(g.object_ref(creature), Q);
    let cards = [
        put(&mut g, Q, "Bear Cub", Zone::Hand),
        put(&mut g, Q, "Hill Giant", Zone::Hand),
    ];
    let mut fork = g.clone();
    settle(&mut g);
    settle(&mut fork);
    assert_eq!(g.snapshot(), fork.snapshot());
    let view = g.observe(P);
    let hits: Vec<_> = cards
        .into_iter()
        .filter(|&id| view.known_hand.contains(&g.object_ref(id)))
        .collect();
    assert_eq!(hits.len(), 1);
    assert!(empty.observe(P).zone_reveals.is_empty());
    for viewer in [P, Q] {
        let reveals = g.observe(viewer).zone_reveals;
        assert_eq!(reveals.len(), 1);
        let hit = reveals[0];
        assert_eq!(
            (hit.card, hit.from, hit.owner),
            (g.object_view(hits[0]).card, Zone::Hand, Q)
        );
    }
    let n = if hits[0] == cards[0] { 2 } else { 4 };
    assert_eq!(g.object_view(creature).damage, n);
    assert_eq!(g.state.players[1].life, 20 - n);
    assert_eq!(g.state.players[0].life, 20);
}

#[test]
fn yeti_only_has_instant_timing_with_a_friendly_green_or_blue_permanent() {
    let mut g = scenario(P);
    g.state.active = Q;
    g.state.step = Step::Upkeep;
    let card = put(&mut g, P, "Hungering Yeti", Zone::Hand);
    put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, P, "Island", Zone::Battlefield);
    put(&mut g, P, "Goblin Piker", Zone::Battlefield);
    reject(&mut g, Action::AnnounceCast { card });
    for name in ["Bear Cub", "Aegis Turtle"] {
        let mut live = g.clone();
        let enabling = put(&mut live, P, name, Zone::Battlefield);
        let mut lost = live.clone();
        lost.move_object(enabling, Zone::Graveyard);
        reject(&mut lost, Action::AnnounceCast { card });
        cast(&mut live, card, None);
        settle(&mut live);
        assert_eq!(stats(&live, card), (4, 4));
    }
}

#[test]
fn noxious_dragon_can_decline_to_destroy_a_creature_with_mana_value_at_most_three() {
    let mut g = scenario(P);
    let dragon = put(&mut g, P, "Noxious Dragon", Zone::Battlefield);
    assert!(g.keywords(dragon).contains(Keywords::FLYING));
    let small = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let three = put(&mut g, Q, "Centaur Courser", Zone::Battlefield);
    let four = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let kill = put(&mut g, P, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(dragon)));
    passes(&mut g);
    assert!(g.legal_actions().contains(&target(small)));
    reject(&mut g, target(four));
    act(&mut g, target(three));
    finish(&mut g);
    let mut stale = g.clone();
    stale.move_object(three, Zone::Exile);
    stale.move_object(three, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.on_battlefield(three));
    passes(&mut g);
    let mut decline = g.clone();
    optional(&mut decline, false);
    assert!(decline.on_battlefield(three));
    optional(&mut g, true);
    assert_eq!(g.object_view(three).zone, Zone::Graveyard);
}

#[test]
fn sureshot_sees_other_friendly_entries_and_shrinks_only_an_opposing_creature() {
    let mut g = scenario(P);
    let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let source = put(&mut g, P, "Orc Sureshot", Zone::Hand);
    let creature = put(&mut g, P, "Bear Cub", Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    assert_eq!(stats(&g, source), (4, 2));
    cast(&mut g, creature, None);
    passes(&mut g);
    reject(&mut g, target(creature));
    act(&mut g, target(foe));
    finish(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, foe), (2, 2));
    g.finish_cleanup();
    assert_eq!(stats(&g, foe), (3, 3));
}
