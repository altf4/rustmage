//! Khans of Tarkir multicolor cards, including the five clan charms.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const PLUS: CounterKind = CounterKind::PlusOne;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn start(g: &mut Game, active: Player, step: Step) {
    g.state.active = active;
    g.begin_step(step);
    g.give_priority();
    g.prepare_triggers();
}

fn attack(g: &mut Game, ids: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in ids {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

fn order_triggers(g: &mut Game) {
    for _ in 0..8 {
        if !matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(g, |action| matches!(action, Action::PutTrigger { .. }));
    }
    panic!("too many triggers");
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

fn spell(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Spell(id),
    }
}

fn finish_targets(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

fn mode(g: &mut Game, name: &str, mode: u16) {
    let card = put(g, P, name, Zone::Hand);
    act(g, Action::AnnounceCast { card });
    act(g, Action::ChooseMode { mode });
}

fn play(g: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    cast(g, card, target);
    settle(g);
    card
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn activate(g: &mut Game, id: CardId, slot: u16) {
    act(g, activation(id, slot));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    settle(g);
}

fn tokens(g: &Game, subtype: &str) -> Vec<CardId> {
    g.controlled_token_ids(P)
        .filter(|&id| g.has_subtype(id, subtype))
        .collect()
}

fn assert_token(g: &Game, id: CardId, size: (i128, i128), color: u8, subtype: &str) {
    let token = g.object_view(id);
    assert!(token.is_token());
    assert!(g.has_subtype(id, subtype));
    assert_eq!(token.colors, color);
    assert_eq!(stats(g, id), size);
}

#[test]
fn abzan_charm_checks_power_at_both_boundaries_and_trades_life_for_private_draws() {
    let mut g = scenario(P);
    let small = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let big = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    g.add_counter(big, PLUS, 1);
    mode(&mut g, "Abzan Charm", 0);
    reject(&mut g, target(small));
    act(&mut g, target(big));
    pay(&mut g);
    let mut shrunk = g.clone();
    shrunk.set_counters(big, Counters::default());
    settle(&mut shrunk);
    assert!(shrunk.on_battlefield(big));
    settle(&mut g);
    assert_eq!(g.object_view(big).zone, Zone::Exile);

    let cards = ["Disenchant", "Hill Giant"].map(|name| put(&mut g, P, name, Zone::Library));
    mode(&mut g, "Abzan Charm", 1);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 18);
    for id in cards {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
        assert!(!g.observe(Q).known_hand.contains(&g.object_ref(id)));
    }
}

#[test]
fn abzan_charm_keeps_the_chosen_counter_shares_when_a_target_leaves() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    mode(&mut g, "Abzan Charm", 2);
    reject(&mut g, Action::FinishTargets);
    act(&mut g, target(other));
    reject(&mut g, target(other));
    let mut one = g.clone();
    act(&mut one, Action::FinishTargets);
    reject(&mut one, Action::AllocateTargetAmount { amount: 1 });
    act(&mut one, Action::AllocateTargetAmount { amount: 2 });
    pay(&mut one);
    settle(&mut one);
    assert_eq!(one.counter_count(other, PLUS), 2);
    act(&mut g, target(ally));
    finish_targets(&mut g);
    reject(&mut g, Action::AllocateTargetAmount { amount: 0 });
    for _ in 0..2 {
        act(&mut g, Action::AllocateTargetAmount { amount: 1 });
    }
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(ally, Zone::Exile);
    stale.move_object(ally, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.counter_count(ally, PLUS), 0);
    assert_eq!(stale.counter_count(other, PLUS), 1);
    settle(&mut g);
    for id in [ally, other] {
        assert_eq!(g.counter_count(id, PLUS), 1);
    }
}

#[test]
fn jeskai_charm_follows_the_owner_allows_any_walker_and_grants_lifelink_to_current_allies() {
    let mut g = scenario(P);
    let stolen = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.change_controller(g.object_ref(stolen), P);
    mode(&mut g, "Jeskai Charm", 0);
    act(&mut g, target(stolen));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.top_library_card(Q), Some(stolen));

    let walker = put(&mut g, P, "Sorin, Solemn Visitor", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    mode(&mut g, "Jeskai Charm", 1);
    reject(&mut g, player(P));
    reject(&mut g, target(foe));
    let mut burn = g.clone();
    act(&mut burn, player(Q));
    pay(&mut burn);
    settle(&mut burn);
    assert_eq!(burn.state.players[Q.index()].life, 16);
    act(&mut g, target(walker));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 1);

    mode(&mut g, "Jeskai Charm", 2);
    pay(&mut g);
    settle(&mut g);
    let late = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    for id in [late, foe] {
        assert_eq!(stats(&g, id), (2, 2));
        assert!(!g.keywords(id).contains(Keywords::LIFELINK));
    }
    assert_eq!(stats(&g, ally), (3, 3));
    attack(&mut g, &[ally]);
    passes(&mut g);
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.players[P.index()].life, 23);
    g.finish_cleanup();
    assert_eq!(stats(&g, ally), (2, 2));
    assert!(!g.keywords(ally).contains(Keywords::LIFELINK));
}

#[test]
fn mardu_charm_damages_a_creature_or_grants_first_strike_only_to_the_new_warriors() {
    let mut g = scenario(P);
    let old = put(&mut g, P, "Chief of the Edge", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    mode(&mut g, "Mardu Charm", 0);
    reject(&mut g, player(Q));
    act(&mut g, target(enemy));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(enemy).damage, 4);

    put(&mut g, P, "Anointed Procession", Zone::Battlefield);
    mode(&mut g, "Mardu Charm", 1);
    pay(&mut g);
    settle(&mut g);
    let warriors = tokens(&g, "Warrior");
    assert_eq!(warriors.len(), 4);
    assert!(!g.keywords(old).contains(Keywords::FIRST_STRIKE));
    for &id in &warriors {
        assert_token(&g, id, (2, 1), colors::WHITE, "Warrior");
        assert!(g.keywords(id).contains(Keywords::FIRST_STRIKE));
    }
    g.move_object(old, Zone::Exile);
    g.finish_cleanup();
    for id in warriors {
        assert_eq!(stats(&g, id), (1, 1));
        assert!(!g.keywords(id).contains(Keywords::FIRST_STRIKE));
    }
}

#[test]
fn mardu_charm_reveals_an_opposing_hand_and_only_discards_a_noncreature_nonland() {
    for matching in [false, true] {
        let mut g = scenario(P);
        let cards = ["Forest", "Ornithopter"].map(|name| put(&mut g, Q, name, Zone::Hand));
        let eligible = matching.then(|| put(&mut g, Q, "Utter End", Zone::Hand));
        mode(&mut g, "Mardu Charm", 2);
        reject(&mut g, player(P));
        act(&mut g, player(Q));
        pay(&mut g);
        passes(&mut g);
        if let Some(id) = eligible {
            assert_eq!(g.actor(), Some(P));
            for card in cards {
                let object = g.object_ref(card);
                reject(&mut g, Action::ChooseRevealedDiscard { object });
            }
            let object = g.object_ref(id);
            act(&mut g, Action::ChooseRevealedDiscard { object });
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        settle(&mut g);
        for card in cards {
            assert!(g.observe(P).known_hand.contains(&g.object_ref(card)));
            assert_eq!(g.object_view(card).zone, Zone::Hand);
        }
    }
}

#[test]
fn sultai_charm_requires_exactly_one_color_or_an_artifact_or_enchantment_or_loots_two() {
    let mut g = scenario(P);
    let mono = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let multi = put(&mut g, Q, "Chief of the Scale", Zone::Battlefield);
    let artifact = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
    let enchantment = put(&mut g, Q, "Secret Plans", Zone::Battlefield);
    mode(&mut g, "Sultai Charm", 0);
    for invalid in [multi, artifact, enchantment] {
        reject(&mut g, target(invalid));
    }
    act(&mut g, target(mono));
    pay(&mut g);
    let mut changed = g.clone();
    changed.turn_permanent_face_down(changed.object_ref(mono));
    settle(&mut changed);
    assert!(changed.on_battlefield(mono));
    settle(&mut g);
    assert_eq!(g.object_view(mono).zone, Zone::Graveyard);
    for id in [artifact, enchantment] {
        let mut removal = g.clone();
        mode(&mut removal, "Sultai Charm", 1);
        reject(&mut removal, target(multi));
        act(&mut removal, target(id));
        pay(&mut removal);
        settle(&mut removal);
        assert_eq!(removal.object_view(id).zone, Zone::Graveyard);
    }
    let [first, second] = ["Island", "Shock"].map(|name| put(&mut g, P, name, Zone::Library));
    mode(&mut g, "Sultai Charm", 2);
    pay(&mut g);
    passes(&mut g);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
    assert!(!g.observe(Q).known_hand.contains(&g.object_ref(first)));
    act(&mut g, Action::Discard { card: second });
    settle(&mut g);
    assert_eq!(g.object_view(second).zone, Zone::Graveyard);
    assert_eq!(g.object_view(first).zone, Zone::Hand);
}

#[test]
fn temur_charm_boosts_the_surviving_ally_even_when_its_fight_is_cancelled() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    mode(&mut g, "Temur Charm", 0);
    reject(&mut g, target(enemy));
    act(&mut g, target(ally));
    reject(&mut g, target(ally));
    act(&mut g, target(enemy));
    finish_targets(&mut g);
    pay(&mut g);
    let mut gone = g.clone();
    gone.move_object(enemy, Zone::Hand);
    settle(&mut gone);
    assert_eq!(stats(&gone, ally), (3, 3));
    assert_eq!(gone.object_view(ally).damage, 0);
    let mut lost = g.clone();
    lost.move_object(ally, Zone::Exile);
    settle(&mut lost);
    assert_eq!(lost.object_view(enemy).damage, 0);
    assert_eq!(stats(&lost, enemy), (2, 2));
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(g.object_view(ally).damage, 2);
    assert_eq!(stats(&g, ally), (3, 3));
    g.finish_cleanup();
    assert_eq!(stats(&g, ally), (2, 2));
}

#[test]
fn temur_charm_taxes_any_spell_by_three_and_checks_live_power_for_blockers() {
    let mut g = scenario(Q);
    let divination = put(&mut g, Q, "Divination", Zone::Hand);
    cast(&mut g, divination, None);
    act(&mut g, Action::Pass);
    mode(&mut g, "Temur Charm", 1);
    act(&mut g, spell(divination));
    pay(&mut g);
    g.state.players[Q.index()].mana = [0, 0, 0, 0, 0, 3];
    passes(&mut g);
    let mut paid = g.clone();
    act(
        &mut paid,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    settle(&mut paid);
    assert_eq!(paid.state.players[Q.index()].cards_drawn_this_turn, 2);
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].cards_drawn_this_turn, 0);

    let mut g = scenario(P);
    let a = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let c = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.add_counter(c, PLUS, 1);
    mode(&mut g, "Temur Charm", 2);
    pay(&mut g);
    settle(&mut g);
    let late = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.add_counter(b, PLUS, 1);
    g.set_counters(c, Counters::default());
    attack(&mut g, &[a]);
    passes(&mut g);
    for blocker in [c, late] {
        reject(
            &mut g,
            Action::Block {
                blocker,
                attacker: a,
            },
        );
    }
    act(
        &mut g,
        Action::Block {
            blocker: b,
            attacker: a,
        },
    );
}

#[test]
fn winterflame_modes_allow_separate_or_identical_targets_and_recheck_each_group() {
    for choice in 0..=2 {
        let mut g = scenario(P);
        let one = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let two = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        mode(&mut g, "Winterflame", choice);
        act(&mut g, target(one));
        if choice == 2 {
            let mut same = g.clone();
            act(&mut same, target(one));
            finish_targets(&mut same);
            pay(&mut same);
            settle(&mut same);
            assert_eq!(same.object_view(one).damage, 2);
            assert!(same.object_view(one).tapped);
            act(&mut g, target(two));
        }
        finish_targets(&mut g);
        pay(&mut g);
        if choice == 2 {
            for (lost, survivor) in [(one, two), (two, one)] {
                let mut branch = g.clone();
                branch.move_object(lost, Zone::Hand);
                settle(&mut branch);
                assert_eq!(branch.object_view(survivor).tapped, survivor == one);
                assert_eq!(
                    branch.object_view(survivor).damage,
                    if survivor == one { 0 } else { 2 }
                );
            }
        }
        settle(&mut g);
        assert_eq!(g.object_view(one).tapped, choice != 1);
        assert_eq!(g.object_view(one).damage, if choice == 1 { 2 } else { 0 });
        assert_eq!(g.object_view(two).damage, if choice == 2 { 2 } else { 0 });
    }
}

#[test]
fn secret_plans_draws_on_turning_up_both_clans_but_only_boosts_controlled_face_down_creatures() {
    use ChoiceColor::*;
    for (name, symbols, payment, brigade) in [
        (
            "Ponyback Brigade",
            [Red, White, Black],
            [1, 0, 1, 1, 0, 2],
            true,
        ),
        (
            "Abomination of Gudul",
            [Black, Green, Blue],
            [0, 1, 1, 0, 1, 2],
            false,
        ),
    ] {
        let mut g = scenario(P);
        put(&mut g, P, "Secret Plans", Zone::Battlefield);
        let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        g.turn_permanent_face_down(g.object_ref(enemy));
        assert_eq!(stats(&g, enemy), (2, 2));
        let card = put(&mut g, P, name, Zone::Hand);
        act(&mut g, Action::AnnounceMorph { card });
        pay(&mut g);
        let spell = g.observe(Q).face_down_spells[0];
        assert_eq!(spell.cause, FaceDownCause::Morph);
        assert_eq!(spell.underlying, None);
        settle(&mut g);
        let card = spell.object.card;
        let object = g.object_ref(card);
        assert!(g.is_face_down(object));
        assert_eq!(g.object_view(card).colors, 0);
        assert_eq!(stats(&g, card), (2, 3));
        assert!(!g.keywords(card).contains(Keywords::FLYING));
        assert!(tokens(&g, "Goblin").is_empty());
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
        let begin = Action::BeginMorphFaceUp {
            object,
            cost: ManaCost::with_symbols(2, &symbols),
        };
        g.state.players[0].mana = [0, 0, 0, 0, 0, 5];
        reject(&mut g, begin.clone());
        g.state.players[0].mana = payment;
        act(&mut g, begin);
        act(&mut g, Action::PayFaceUp { payment });
        order_triggers(&mut g);
        settle(&mut g);
        assert_eq!(object, g.object_ref(card));
        assert!(!g.is_face_down(object));
        assert_eq!(g.counter_count(card, PLUS), 0);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        if brigade {
            assert_eq!(stats(&g, card), (2, 2));
            assert_goblins(&g);
        } else {
            assert_eq!(stats(&g, card), (3, 4));
            assert!(g.keywords(card).contains(Keywords::FLYING));
        }
    }
    let mut g = scenario(P);
    put(&mut g, P, "Secret Plans", Zone::Battlefield);
    play(&mut g, "Ponyback Brigade", None);
    assert_goblins(&g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
}

fn assert_goblins(g: &Game) {
    let goblins = tokens(g, "Goblin");
    assert_eq!(goblins.len(), 3);
    for id in goblins {
        assert_token(g, id, (1, 1), colors::RED, "Goblin");
        assert!(!g.object_view(id).tapped);
    }
    assert!(g.state.attackers.is_empty());
}

#[test]
fn gudul_may_loot_only_after_connecting_with_a_player() {
    let mut g = scenario(P);
    let horror = put(&mut g, P, "Abomination of Gudul", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let old = put(&mut g, P, "Hill Giant", Zone::Hand);
    let drawn = put(&mut g, P, "Shock", Zone::Library);
    attack(&mut g, &[horror]);
    passes(&mut g);
    reject(
        &mut g,
        Action::Block {
            attacker: horror,
            blocker: bear,
        },
    );
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 17);
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.top_library_card(P), Some(drawn));
    act(&mut g, Action::ChooseOptional { accept: true });
    act(&mut g, Action::Discard { card: old });
    settle(&mut g);
    assert_eq!(g.object_view(old).zone, Zone::Graveyard);
    assert_eq!(g.object_view(drawn).zone, Zone::Hand);
}

#[test]
fn abzan_ascendancy_counts_nontoken_deaths_when_duneblast_spares_an_opposing_hexproof_creature() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Narset, Enlightened Master", Zone::Battlefield);
    mode(&mut g, "Mardu Charm", 1);
    pay(&mut g);
    settle(&mut g);
    let warriors = tokens(&g, "Warrior");
    play(&mut g, "Abzan Ascendancy", None);
    for id in [bear, giant].into_iter().chain(warriors) {
        assert_eq!(g.counter_count(id, PLUS), 1);
    }
    assert_eq!(g.counter_count(enemy, PLUS), 0);
    let spell = put(&mut g, P, "Duneblast", Zone::Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    let mut all = g.clone();
    act(&mut all, Action::ChooseOptional { accept: false });
    order_triggers(&mut all);
    settle(&mut all);
    assert!(!all.on_battlefield(enemy));
    let object = g.object_ref(enemy);
    act(&mut g, Action::ChooseEffectObject { object });
    order_triggers(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(enemy));
    for game in [&all, &g] {
        assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
        assert_eq!(game.object_view(giant).zone, Zone::Graveyard);
        assert!(tokens(game, "Warrior").is_empty());
        let spirits = tokens(game, "Spirit");
        assert_eq!(spirits.len(), 2);
        for spirit in spirits {
            assert_token(game, spirit, (1, 1), colors::WHITE, "Spirit");
            assert!(game.keywords(spirit).contains(Keywords::FLYING));
        }
    }
}

#[test]
fn anafenza_targets_another_tapped_ally_and_fortress_untaps_only_marked_creatures() {
    let mut g = scenario(P);
    let leader = put(&mut g, P, "Anafenza, the Foremost", Zone::Battlefield);
    let fortress = put(&mut g, P, "Ivorytusk Fortress", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    for id in [bear, enemy, land] {
        g.state.objects[id as usize].tapped = true;
    }
    attack(&mut g, &[leader, fortress]);
    for invalid in [leader, enemy, other, land] {
        reject(&mut g, target(invalid));
    }
    assert!(g.legal_actions().contains(&target(bear)));
    act(&mut g, target(fortress));
    let mut untapped = g.clone();
    untapped.state.objects[fortress as usize].tapped = false;
    settle(&mut untapped);
    assert_eq!(untapped.counter_count(fortress, PLUS), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(fortress, PLUS), 1);
    for id in [bear, land] {
        g.add_counter(id, PLUS, 1);
    }
    g.add_counter(bear, CounterKind::Stun, 1);
    g.state.step = Step::End;
    passes(&mut g);
    assert_eq!(g.state.active, Q);
    assert_eq!(g.state.step, Step::Upkeep);
    assert!(!g.object_view(fortress).tapped);
    for id in [leader, bear, land] {
        assert!(g.object_view(id).tapped);
    }
    assert_eq!(g.counter_count(bear, CounterKind::Stun), 0);
}

#[test]
fn anafenza_replaces_opponent_owned_deaths_and_library_creatures_even_under_changed_control() {
    let mut g = scenario(P);
    put(&mut g, Q, "Anafenza, the Foremost", Zone::Battlefield);
    let stolen = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.change_controller(g.object_ref(stolen), Q);
    play(&mut g, "Murder", Some(Target::Card(stolen)));
    assert_eq!(g.object_view(stolen).zone, Zone::Exile);
    let [a, b] = ["Bear Cub", "Hill Giant"].map(|name| put(&mut g, P, name, Zone::Library));
    let land = put(&mut g, P, "Island", Zone::Library);
    play(&mut g, "Sidisi, Brood Tyrant", None);
    for id in [a, b] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    assert!(tokens(&g, "Zombie").is_empty());
}

#[test]
fn ankle_shanker_grants_both_keywords_before_combat_damage_to_all_current_allies() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let goblin = play(&mut g, "Ankle Shanker", None);
    assert!(g.keywords(goblin).contains(Keywords::HASTE));
    attack(&mut g, &[goblin]);
    settle(&mut g);
    let late = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    for keyword in [Keywords::FIRST_STRIKE, Keywords::DEATHTOUCH] {
        for id in [ally, goblin, enemy, late] {
            assert_eq!(g.keywords(id).contains(keyword), id == ally || id == goblin);
        }
    }
    passes(&mut g);
    act(
        &mut g,
        Action::Block {
            attacker: goblin,
            blocker: enemy,
        },
    );
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(g.object_view(goblin).damage, 0);
    g.finish_cleanup();
    assert_eq!(g.keywords(ally), Keywords::NONE);
}

#[test]
fn avalanche_tusker_and_mardu_roughrider_impose_opposite_blocking_restrictions() {
    for (name, must) in [("Avalanche Tusker", true), ("Mardu Roughrider", false)] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Battlefield);
        let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let walker = put(&mut g, Q, "Sorin, Solemn Visitor", Zone::Battlefield);
        g.add_counter(walker, CounterKind::Loyalty, 4);
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        let defender = g.object_ref(walker);
        act(&mut g, Action::AttackPlaneswalker { card, defender });
        act(&mut g, Action::FinishAttackers);
        assert_eq!(g.legal_actions().contains(&target(ally)), !must);
        act(&mut g, target(blocker));
        settle(&mut g);
        let mut unable = g.clone();
        unable.state.objects[blocker as usize].tapped = true;
        passes(&mut unable);
        act(&mut unable, Action::FinishBlockers);
        passes(&mut g);
        let block = Action::Block {
            attacker: card,
            blocker,
        };
        if must {
            reject(&mut g, Action::FinishBlockers);
            act(&mut g, block);
        } else {
            reject(&mut g, block);
        }
        act(&mut g, Action::FinishBlockers);
    }
}

#[test]
fn warrior_chiefs_exclude_themselves_and_kin_tree_invocation_preserves_its_sampled_size() {
    let mut g = scenario(P);
    play(&mut g, "Kin-Tree Invocation", None);
    assert!(tokens(&g, "Spirit").is_empty());
    let edge = put(&mut g, P, "Chief of the Edge", Zone::Battlefield);
    let scale = put(&mut g, P, "Chief of the Scale", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Avalanche Tusker", Zone::Battlefield);
    put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    assert_eq!(stats(&g, edge), (3, 3));
    assert_eq!(stats(&g, scale), (3, 3));
    assert_eq!(stats(&g, bear), (2, 2));
    assert_eq!(stats(&g, enemy), (6, 4));
    let spell = put(&mut g, P, "Kin-Tree Invocation", Zone::Hand);
    cast(&mut g, spell, None);
    g.add_counter(edge, PLUS, 1);
    settle(&mut g);
    let spirits = tokens(&g, "Spirit");
    assert_eq!(spirits.len(), 1);
    let token = spirits[0];
    assert_eq!(g.object_view(token).card, Card::from_catalogue_id(19316));
    assert!(!g.object_view(token).card.has_rules_abilities());
    assert_token(&g, token, (5, 5), colors::BLACK | colors::GREEN, "Warrior");
    g.move_object(edge, Zone::Hand);
    assert_eq!(stats(&g, token), (4, 5));
    assert_eq!(stats(&g, scale), (2, 3));
    g.move_object(scale, Zone::Hand);
    assert_eq!(stats(&g, token), (4, 4));
}

#[test]
fn deflecting_palm_chooses_a_spell_source_during_resolution_and_hits_its_controller() {
    let mut g = scenario(Q);
    let shock = put(&mut g, Q, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(P)));
    act(&mut g, Action::Pass);
    let palm = put(&mut g, P, "Deflecting Palm", Zone::Hand);
    cast(&mut g, palm, None);
    passes(&mut g);
    let source = g.object_ref(shock);
    assert!(
        g.observe(P)
            .damage_source_choice
            .unwrap()
            .candidates
            .contains(&source)
    );
    assert!(g.observe(Q).damage_source_choice.is_none());
    act(&mut g, Action::ChooseDamageSource { source });
    assert_eq!(g.state.stack.len(), 1);
    passes(&mut g);
    assert!(g.state.stack.is_empty());
    assert_eq!(g.state.players[0].life, 20);
    assert_eq!(g.state.players[1].life, 18);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    let next = put(&mut g, Q, "Shock", Zone::Hand);
    cast(&mut g, next, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 18);
}

#[test]
fn jeskai_ascendancy_and_sage_trigger_separately_before_the_noncreature_spell_resolves() {
    let mut g = scenario(P);
    put(&mut g, P, "Jeskai Ascendancy", Zone::Battlefield);
    let sage = play(&mut g, "Sage of the Inward Eye", None);
    assert_eq!(g.keywords(sage), Keywords::FLYING);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    for id in [sage, bear, foe] {
        g.state.objects[id as usize].tapped = true;
    }
    let old = put(&mut g, P, "Hill Giant", Zone::Hand);
    let drawn = put(&mut g, P, "Island", Zone::Library);
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(Q)));
    assert_eq!(g.state.ordering_triggers.len(), 3);
    order_triggers(&mut g);
    assert_eq!(g.state.stack.len(), 4);
    for _ in 0..3 {
        passes(&mut g);
        if g.legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
        {
            let mut decline = g.clone();
            act(&mut decline, Action::ChooseOptional { accept: false });
            assert_eq!(decline.top_library_card(P), Some(drawn));
            act(&mut g, Action::ChooseOptional { accept: true });
            act(&mut g, Action::Discard { card: old });
        }
    }
    assert_eq!(g.state.players[1].life, 20);
    assert_eq!(g.object_view(old).zone, Zone::Graveyard);
    assert_eq!(g.object_view(drawn).zone, Zone::Hand);
    let late = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    for id in [sage, bear, foe, late] {
        assert_eq!(
            g.keywords(id).contains(Keywords::LIFELINK),
            id == sage || id == bear
        );
        assert_eq!(g.object_view(id).tapped, id == foe);
    }
    assert_eq!(stats(&g, sage), (4, 5));
    assert_eq!(stats(&g, bear), (3, 3));
    assert_eq!(stats(&g, foe), (3, 3));
    assert_eq!(stats(&g, late), (2, 2));
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
    g.finish_cleanup();
    assert_eq!(g.keywords(sage), Keywords::FLYING);
    assert_eq!(stats(&g, bear), (2, 2));
}

#[test]
fn kheru_lich_lord_samples_an_own_creature_then_exiles_on_exit_or_its_controllers_next_end() {
    let mut g = scenario(P);
    put(&mut g, P, "Kheru Lich Lord", Zone::Battlefield);
    let bodies = ["Bear Cub", "Hill Giant"].map(|name| put(&mut g, P, name, Zone::Graveyard));
    let other = put(&mut g, Q, "Grizzly Bears", Zone::Graveyard);
    let spell = put(&mut g, P, "Shock", Zone::Graveyard);
    start(&mut g, Q, Step::Upkeep);
    assert!(g.state.stack.is_empty());
    start(&mut g, P, Step::Upkeep);
    let payment = [0, 0, 1, 0, 0, 2];
    g.state.players[0].mana = payment;
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert!(bodies.iter().all(|&id| !decline.on_battlefield(id)));
    act(&mut g, Action::PayResolutionMana { payment });
    settle(&mut g);
    let returned: Vec<_> = bodies
        .into_iter()
        .filter(|&id| g.on_battlefield(id))
        .collect();
    assert_eq!(returned.len(), 1);
    let body = returned[0];
    for id in [other, spell] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    let mut bounce = g.clone();
    bounce.state.players[0].mana = [8; 6];
    play(&mut bounce, "Unsummon", Some(Target::Card(body)));
    assert_eq!(bounce.object_view(body).zone, Zone::Exile);
    g.change_controller(g.object_ref(body), Q);
    start(&mut g, Q, Step::End);
    settle(&mut g);
    for keyword in [Keywords::FLYING, Keywords::TRAMPLE, Keywords::HASTE] {
        assert!(g.keywords(body).contains(keyword));
    }
    start(&mut g, P, Step::End);
    settle(&mut g);
    assert_eq!(g.object_view(body).zone, Zone::Exile);
}

#[test]
fn mardu_ascendancy_creates_only_for_nontoken_attackers_and_can_be_sacrificed_between_triggers() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Mardu Ascendancy", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let token = spawn(&mut g, P, Card::DrakeToken, Zone::Battlefield);
    let walker = put(&mut g, Q, "Sorin, Solemn Visitor", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    attack(&mut g, &[bear, giant, token]);
    assert_eq!(g.state.ordering_triggers.len(), 2);
    order_triggers(&mut g);
    passes(&mut g);
    let defender = CombatDefender::Planeswalker(g.object_ref(walker));
    act(&mut g, Action::ChooseMobilizeDefender { defender });
    let first = tokens(&g, "Goblin")[0];
    assert!(
        g.state
            .attackers
            .iter()
            .any(|a| a.card == first && a.defender == Some(defender))
    );
    act(&mut g, activation(source, 0));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    passes(&mut g);
    assert_eq!(stats(&g, bear), (2, 5));
    passes(&mut g);
    act(
        &mut g,
        Action::ChooseMobilizeDefender {
            defender: CombatDefender::Player(Q),
        },
    );
    settle(&mut g);
    let goblins = tokens(&g, "Goblin");
    assert_eq!(goblins.len(), 2);
    assert_eq!(g.declared_attackers_this_turn(P), 3);
    for id in goblins {
        assert_token(
            &g,
            id,
            (1, if id == first { 4 } else { 1 }),
            colors::RED,
            "Goblin",
        );
        assert!(g.object_view(id).tapped);
        let expected = if id == first {
            defender
        } else {
            CombatDefender::Player(Q)
        };
        assert!(
            g.state
                .attackers
                .iter()
                .any(|a| a.card == id && a.defender == Some(expected))
        );
    }
    g.finish_cleanup();
    assert_eq!(stats(&g, first), (1, 1));
}

#[test]
fn master_the_way_uses_post_draw_hand_size_but_requires_a_remaining_target_to_draw() {
    let mut g = scenario(P);
    let creature = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let spell = put(&mut g, P, "Master the Way", Zone::Hand);
    let drawn = put(&mut g, P, "Shock", Zone::Library);
    for name in ["Bear Cub", "Hill Giant"] {
        put(&mut g, P, name, Zone::Hand);
    }
    let mut player = g.clone();
    cast(&mut player, spell, Some(Target::Player(Q)));
    settle(&mut player);
    assert_eq!(player.state.players[1].life, 17);
    cast(&mut g, spell, Some(Target::Card(creature)));
    let mut gone = g.clone();
    gone.move_object(creature, Zone::Hand);
    settle(&mut gone);
    assert_eq!(gone.top_library_card(P), Some(drawn));
    settle(&mut g);
    assert_eq!(g.object_view(drawn).zone, Zone::Hand);
    assert_eq!(g.object_view(creature).damage, 3);
}

#[test]
fn mindswipe_hits_the_controller_whether_the_tax_is_paid_or_declined() {
    for (value, paid) in [(0, true), (2, true), (2, false)] {
        let mut g = scenario(Q);
        let victim = put(&mut g, Q, "Hill Giant", Zone::Hand);
        let card = put(&mut g, P, "Mindswipe", Zone::Hand);
        cast(&mut g, victim, None);
        act(&mut g, Action::Pass);
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseX { value });
        act(&mut g, spell(victim));
        pay(&mut g);
        let payment = [0, 0, 0, 0, 0, value];
        g.state.players[1].mana = payment;
        passes(&mut g);
        if value != 0
            || g.legal_actions()
                .contains(&Action::PayResolutionMana { payment })
        {
            assert_eq!(g.actor(), Some(Q));
            act(
                &mut g,
                if paid {
                    Action::PayResolutionMana { payment }
                } else {
                    Action::DeclineResolutionMana
                },
            );
        }
        settle(&mut g);
        assert_eq!(g.state.players[1].life, if value == 0 { 20 } else { 18 });
        assert_eq!(g.on_battlefield(victim), paid);
    }
}

fn free(card: CardId, face: CastFace) -> Action {
    Action::AnnounceExileFree {
        card,
        face,
        flash_surcharge: false,
    }
}

fn finish_free(g: &mut Game) {
    if g.state.announcing.is_some() {
        pay(g);
    }
    let cast = g.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.origin, Zone::Exile);
    assert_eq!(cast.method, CastMethod::Free);
    assert_eq!(cast.payment, [0; 6]);
}

#[test]
fn narset_grants_free_noncreature_spell_faces_with_normal_timing_only_this_turn() {
    let mut g = scenario(P);
    let narset = put(&mut g, P, "Narset, Enlightened Master", Zone::Battlefield);
    for keyword in [Keywords::FIRST_STRIKE, Keywords::HEXPROOF] {
        assert!(g.keywords(narset).contains(keyword));
    }
    let cards = ["Frolicking Familiar", "Ornithopter", "Forest", "Divination"]
        .map(|name| put(&mut g, P, name, Zone::Library));
    let [adventure, artifact, land, draw] = cards;
    attack(&mut g, &[narset]);
    g.move_object(narset, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.observe(P).exile_permissions.len(), 4);
    for card in cards {
        assert_eq!(g.object_view(card).zone, Zone::Exile);
        reject(&mut g, free(card, CastFace::Normal));
    }
    g.state.players[0].mana = [0; 6];
    act(&mut g, free(adventure, CastFace::Adventure));
    act(&mut g, player(Q));
    finish_free(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 19);
    start(&mut g, P, Step::Main2);
    reject(&mut g, Action::PlayLand { card: land });
    reject(&mut g, free(artifact, CastFace::Normal));
    let mut expired = g.clone();
    expired.state.step = Step::End;
    passes(&mut expired);
    assert!(expired.observe(P).exile_permissions.is_empty());
    assert_eq!(expired.object_view(draw).zone, Zone::Exile);
    act(&mut g, free(draw, CastFace::Normal));
    finish_free(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
}

#[test]
fn villainous_wealth_uses_the_chosen_x_for_both_the_exile_count_and_immediate_spell_ceiling() {
    for value in [0, 4] {
        let mut g = scenario(P);
        let below = put(&mut g, Q, "Plains", Zone::Library);
        let [first, second, large, land] =
            ["Hill Giant", "Bear Cub", "Colossal Dreadmaw", "Forest"]
                .map(|name| put(&mut g, Q, name, Zone::Library));
        let card = put(&mut g, P, "Villainous Wealth", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseX { value });
        reject(&mut g, player(P));
        act(&mut g, player(Q));
        pay(&mut g);
        passes(&mut g);
        if value == 0 {
            assert_eq!(g.top_library_card(Q), Some(land));
            assert_eq!(g.state.pending, Pending::Priority);
            continue;
        }
        assert_eq!(g.top_library_card(Q), Some(below));
        let immediate = |id| Action::CastExiledDuringResolution {
            object: g.object_ref(id),
            face: CastFace::Normal,
        };
        let [cast_first, cast_second, too_big, not_spell] =
            [first, second, large, land].map(immediate);
        reject(&mut g, too_big);
        reject(&mut g, not_spell);
        let mut decline = g.clone();
        act(&mut decline, Action::FinishResolutionCasts);
        reject(&mut decline, free(first, CastFace::Normal));
        for action in [cast_second, cast_first] {
            act(&mut g, action);
            finish_free(&mut g);
        }
        act(&mut g, Action::FinishResolutionCasts);
        assert_eq!(g.state.stack.len(), 2);
        assert_eq!(g.state.stack.last().unwrap().source.unwrap().id, first);
        settle(&mut g);
        for id in [first, second] {
            assert!(g.on_battlefield(id));
            assert_eq!(g.object_view(id).owner, Q);
            assert_eq!(g.object_view(id).controller, P);
        }
        for id in [large, land] {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
        }
    }
}

#[test]
fn rakshasa_deathdealer_pumps_repeatedly_and_regeneration_cannot_stop_utter_end() {
    let mut g = scenario(P);
    let demon = put(&mut g, P, "Rakshasa Deathdealer", Zone::Battlefield);
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    let original = g.object_ref(demon);
    for _ in 0..2 {
        activate(&mut g, demon, 0);
    }
    assert_eq!(stats(&g, demon), (6, 6));
    activate(&mut g, demon, 1);
    let mut murder = g.clone();
    play(&mut murder, "Murder", Some(Target::Card(demon)));
    assert_eq!(murder.object_ref(demon), original);
    assert!(murder.object_view(demon).tapped);
    murder.finish_cleanup();
    assert_eq!(stats(&murder, demon), (2, 2));
    let card = put(&mut g, P, "Utter End", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, target(land));
    act(&mut g, target(demon));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(demon).zone, Zone::Exile);
}

#[test]
fn rakshasa_vizier_gets_one_trigger_for_a_whole_delve_payment() {
    let mut g = scenario(P);
    let vizier = put(&mut g, P, "Rakshasa Vizier", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Rakshasa Vizier", Zone::Battlefield);
    let fuel = ["Forest", "Hill Giant", "Shock"].map(|name| put(&mut g, P, name, Zone::Graveyard));
    let card = put(&mut g, P, "Gurmag Angler", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    act(&mut g, Action::BeginDelve);
    act(&mut g, Action::ChooseCastCost { clause: 0 });
    for id in fuel {
        let object = g.object_ref(id);
        act(&mut g, Action::ChooseDelver { object });
    }
    pay(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    g.move_object(fuel[0], Zone::Hand);
    settle(&mut g);
    assert_eq!(g.counter_count(vizier, PLUS), 3);
    assert_eq!(g.counter_count(enemy, PLUS), 0);
}

#[test]
fn sidisi_creates_once_for_each_mill_or_soothsayer_batch_containing_multiple_creatures() {
    let mut g = scenario(P);
    for name in ["Bear Cub", "Island", "Hill Giant"] {
        put(&mut g, P, name, Zone::Library);
    }
    let sidisi = play(&mut g, "Sidisi, Brood Tyrant", None);
    let zombies = tokens(&g, "Zombie");
    assert_eq!(zombies.len(), 1);
    assert_token(&g, zombies[0], (2, 2), colors::BLACK, "Zombie");
    let outside = put(&mut g, P, "Island", Zone::Library);
    let [first, second, third, pick] = ["Bear Cub", "Hill Giant", "Island", "Shock"]
        .map(|name| put(&mut g, P, name, Zone::Library));
    let soothsayer = put(&mut g, P, "Sultai Soothsayer", Zone::Hand);
    cast(&mut g, soothsayer, None);
    passes(&mut g);
    passes(&mut g);
    assert_eq!(g.observe(P).library_selection.unwrap().remaining.len(), 4);
    assert!(g.observe(Q).library_selection.is_none());
    reject(&mut g, Action::SelectLibrary { card: outside });
    reject(&mut g, Action::FinishLibrarySelection);
    act(&mut g, Action::SelectLibrary { card: pick });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert_eq!(g.object_view(pick).zone, Zone::Hand);
    assert!(!g.observe(Q).known_hand.contains(&g.object_ref(pick)));
    for id in [first, second, third] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.top_library_card(P), Some(outside));
    assert_eq!(tokens(&g, "Zombie").len(), 2);
    for name in ["Bear Cub", "Island", "Hill Giant"] {
        put(&mut g, P, name, Zone::Library);
    }
    g.state.objects[sidisi as usize].summoning_sick = false;
    attack(&mut g, &[sidisi]);
    settle(&mut g);
    assert_eq!(g.top_library_card(P), Some(outside));
    assert_eq!(tokens(&g, "Zombie").len(), 3);
}

#[test]
fn sultai_ascendancy_privately_surveils_each_own_upkeep_and_can_trigger_sidisi() {
    let mut g = scenario(P);
    put(&mut g, P, "Sidisi, Brood Tyrant", Zone::Battlefield);
    put(&mut g, P, "Sultai Ascendancy", Zone::Battlefield);
    let keep = put(&mut g, P, "Island", Zone::Library);
    let creature = put(&mut g, P, "Bear Cub", Zone::Library);
    start(&mut g, Q, Step::Upkeep);
    assert!(g.state.stack.is_empty());
    start(&mut g, P, Step::Upkeep);
    passes(&mut g);
    assert!(g.observe(P).library_choice.is_some());
    assert!(g.observe(Q).library_choice.is_none());
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: creature,
            destination: LibraryDestination::Graveyard,
        },
    );
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: keep,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut g);
    assert_eq!(g.top_library_card(P), Some(keep));
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(tokens(&g, "Zombie").len(), 1);
}

#[test]
fn sorin_grants_lifelink_to_a_fixed_cohort_through_the_opposing_turn_or_creates_a_flying_vampire() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let sorin = play(&mut g, "Sorin, Solemn Visitor", None);
    assert_eq!(g.counter_count(sorin, CounterKind::Loyalty), 4);
    reject(&mut g, activation(sorin, 2));
    let mut vampire = g.clone();
    activate(&mut vampire, sorin, 1);
    assert_eq!(vampire.counter_count(sorin, CounterKind::Loyalty), 2);
    let created = tokens(&vampire, "Vampire");
    assert_eq!(created.len(), 1);
    let id = created[0];
    assert_eq!(vampire.object_view(id).card, Card::from_catalogue_id(19313));
    assert_token(&vampire, id, (2, 2), colors::BLACK, "Vampire");
    assert_eq!(vampire.keywords(id), Keywords::FLYING);
    activate(&mut g, sorin, 0);
    assert_eq!(g.counter_count(sorin, CounterKind::Loyalty), 5);
    reject(&mut g, activation(sorin, 1));
    let late = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.state.step = Step::End;
    passes(&mut g);
    assert_eq!(g.state.active, Q);
    assert_eq!(stats(&g, ally), (3, 2));
    assert!(g.keywords(ally).contains(Keywords::LIFELINK));
    for id in [late, enemy] {
        assert_eq!(stats(&g, id), (2, 2));
        assert!(!g.keywords(id).contains(Keywords::LIFELINK));
    }
    g.state.step = Step::End;
    passes(&mut g);
    assert_eq!(g.state.active, P);
    assert_eq!(stats(&g, ally), (2, 2));
    assert!(!g.keywords(ally).contains(Keywords::LIFELINK));
}

#[test]
fn sorins_emblem_outlives_him_and_lets_only_the_upkeep_opponent_choose_a_creature() {
    let mut g = scenario(P);
    let sorin = play(&mut g, "Sorin, Solemn Visitor", None);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let victim = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let survivor = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.add_counter(sorin, CounterKind::Loyalty, 2);
    activate(&mut g, sorin, 2);
    assert_eq!(g.object_view(sorin).zone, Zone::Graveyard);
    for viewer in [P, Q] {
        assert!(
            g.observe(viewer)
                .objects
                .iter()
                .any(|row| row.zone == Zone::Command && row.card == Card::from_catalogue_id(19318))
        );
    }
    start(&mut g, P, Step::Upkeep);
    assert!(g.state.stack.is_empty());
    start(&mut g, Q, Step::Upkeep);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    let object = g.object_ref(ally);
    reject(&mut g, Action::Sacrifice { object });
    let object = g.object_ref(victim);
    act(&mut g, Action::Sacrifice { object });
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    assert!(g.on_battlefield(survivor));
    assert!(g.on_battlefield(ally));
}

#[test]
fn surrak_flashes_in_through_a_counter_and_protects_creature_spells_while_present() {
    let mut g = scenario(Q);
    let surrak = put(&mut g, P, "Surrak Dragonclaw", Zone::Hand);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let answer = put(&mut g, Q, "Counterspell", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, surrak, None);
    act(&mut g, Action::Pass);
    cast(&mut g, answer, Some(Target::Spell(surrak)));
    settle(&mut g);
    assert!(g.on_battlefield(surrak));
    for id in [surrak, ally, enemy] {
        assert_eq!(g.keywords(id).contains(Keywords::TRAMPLE), id == ally);
    }
    start(&mut g, P, Step::Main1);
    let victim = put(&mut g, P, "Grizzly Bears", Zone::Hand);
    let card = put(&mut g, Q, "Trap Essence", Zone::Hand);
    cast(&mut g, victim, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::AnnounceCast { card });
    act(&mut g, spell(victim));
    let mut none = g.clone();
    act(&mut none, Action::FinishTargets);
    pay(&mut none);
    none.move_object(surrak, Zone::Hand);
    settle(&mut none);
    assert_eq!(none.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(none.counter_count(ally, PLUS), 0);
    act(&mut g, target(ally));
    finish_targets(&mut g);
    pay(&mut g);
    let mut missing = g.clone();
    missing.move_object(victim, Zone::Exile);
    settle(&mut missing);
    assert_eq!(missing.counter_count(ally, PLUS), 2);
    settle(&mut g);
    assert!(g.on_battlefield(victim));
    assert!(g.keywords(victim).contains(Keywords::TRAMPLE));
    assert_eq!(g.counter_count(ally, PLUS), 2);
}

#[test]
fn trap_essence_still_counters_the_creature_when_the_optional_recipient_leaves() {
    let mut g = scenario(P);
    let answer = put(&mut g, Q, "Trap Essence", Zone::Hand);
    let recipient = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let mut invalid = g.clone();
    let draw = put(&mut invalid, P, "Divination", Zone::Hand);
    cast(&mut invalid, draw, None);
    act(&mut invalid, Action::Pass);
    reject(&mut invalid, Action::AnnounceCast { card: answer });
    let creature = put(&mut g, P, "Hill Giant", Zone::Hand);
    cast(&mut g, creature, None);
    act(&mut g, Action::Pass);
    announce(
        &mut g,
        answer,
        &[Target::Spell(creature), Target::Card(recipient)],
    );
    g.move_object(recipient, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn warden_of_the_eye_must_recover_an_own_noncreature_nonland_card() {
    let mut g = scenario(P);
    let wanted = put(&mut g, P, "Sultai Charm", Zone::Graveyard);
    let creature = put(&mut g, P, "Ornithopter", Zone::Graveyard);
    let land = put(&mut g, P, "Island", Zone::Graveyard);
    let enemy = put(&mut g, Q, "Divination", Zone::Graveyard);
    let card = put(&mut g, P, "Warden of the Eye", Zone::Hand);
    cast(&mut g, card, None);
    passes(&mut g);
    reject(&mut g, Action::FinishTargets);
    for wrong in [land, creature, enemy] {
        reject(&mut g, target(wrong));
    }
    act(&mut g, target(wanted));
    let mut changed = g.clone();
    changed.move_object(wanted, Zone::Exile);
    changed.move_object(wanted, Zone::Graveyard);
    settle(&mut changed);
    assert_eq!(changed.object_view(wanted).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(wanted).zone, Zone::Hand);
}

#[test]
fn zurgo_must_attack_immediately_survives_lethal_damage_and_counts_the_blockers_death() {
    let mut g = scenario(P);
    let blocker = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let zurgo = play(&mut g, "Zurgo Helmsmasher", None);
    assert!(g.keywords(zurgo).contains(Keywords::HASTE));
    assert!(g.keywords(zurgo).contains(Keywords::INDESTRUCTIBLE));
    play(&mut g, "Murder", Some(Target::Card(zurgo)));
    assert!(g.on_battlefield(zurgo));
    start(&mut g, P, Step::BeginCombat);
    passes(&mut g);
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: zurgo });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    act(
        &mut g,
        Action::Block {
            attacker: zurgo,
            blocker,
        },
    );
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(g.object_view(zurgo).damage, 6);
    assert_eq!(g.counter_count(zurgo, PLUS), 1);
    g.state.step = Step::End;
    passes(&mut g);
    assert_eq!(g.state.active, Q);
    assert!(!g.keywords(zurgo).contains(Keywords::INDESTRUCTIBLE));
    g.state.players[1].mana = [8; 6];
    let removal = put(&mut g, Q, "Murder", Zone::Hand);
    cast(&mut g, removal, Some(Target::Card(zurgo)));
    settle(&mut g);
    assert_eq!(g.object_view(zurgo).zone, Zone::Graveyard);
}
