use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn progress(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..36 {
        if ready(game) {
            return;
        }
        choose(game, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishAttackers
                    | Action::FinishBlockers
            )
        });
    }
    panic!("WAR scenario did not reach its decision");
}

fn activate(game: &mut Game, card: CardId, ability: u16, targets: &[Target]) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    for &target in targets {
        act(game, Action::ChooseTarget { target });
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn planeswalker(game: &mut Game, player: Player, name: &str) -> CardId {
    let card = put(game, player, name, Zone::Hand);
    cast(game, card, None);
    settle(game);
    card
}

fn begin_combat(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    progress(game, |g| g.state.pending == Pending::Attackers);
}

fn finish_library_pick(game: &mut Game, card: CardId) {
    act(game, Action::SelectLibrary { card });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(game, Action::FinishLibrarySelection);
    }
}

#[test]
fn domri_boosts_his_creatures_and_grants_mana_cast_protection_and_a_fight() {
    let mut game = scenario(P);
    let domri = planeswalker(&mut game, P, "Domri, Anarch of Bolas");
    let ours = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    assert_eq!(stats(&game, ours), (3, 2));
    assert_eq!(stats(&game, theirs), (3, 3));
    let mut combat = game.clone();
    activate(
        &mut combat,
        domri,
        1,
        &[Target::Card(ours), Target::Card(theirs)],
    );
    settle(&mut combat);
    assert_eq!(combat.object_view(theirs).zone, Zone::Graveyard);
    assert_eq!(combat.object_view(ours).zone, Zone::Graveyard);
    activate(&mut game, domri, 0, &[]);
    passes(&mut game);
    let production = [0, 0, 0, 1, 0, 0];
    act(&mut game, Action::ChooseMana { production });
    let creature = put(&mut game, P, "Bear Cub", Zone::Hand);
    let counter = put(&mut game, Q, "Cancel", Zone::Hand);
    cast(&mut game, creature, None);
    if game.semantic_actor() != Some(Q) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, counter, Some(Target::Spell(creature)));
    settle(&mut game);
    assert!(game.on_battlefield(creature));
}

#[test]
fn dovin_taxes_opposing_artifact_spells_and_prevents_damage_to_his_chosen_permanent() {
    let mut game = scenario(P);
    let dovin = planeswalker(&mut game, P, "Dovin, Hand of Control");
    let creature = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let artifact = put(&mut game, Q, "Mazemind Tome", Zone::Hand);
    let mut opponent = game.clone();
    opponent.state.active = Q;
    opponent.state.priority = Q;
    opponent.state.players[Q.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut opponent, Action::AnnounceCast { card: artifact });
    opponent.state.players[Q.index()].mana = [0, 0, 0, 0, 0, 3];
    assert!(
        opponent
            .legal_actions()
            .contains(&Action::AnnounceCast { card: artifact })
    );
    activate(&mut game, dovin, 0, &[Target::Card(creature)]);
    settle(&mut game);
    let damage = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, damage, Some(Target::Card(creature)));
    settle(&mut game);
    assert!(game.on_battlefield(creature));
    assert_eq!(game.object_view(creature).damage, 0);
}

#[test]
fn dreadhorde_butcher_grows_on_combat_damage_and_uses_that_power_when_it_dies() {
    let mut game = scenario(P);
    let butcher = put(&mut game, P, "Dreadhorde Butcher", Zone::Hand);
    cast(&mut game, butcher, None);
    settle(&mut game);
    assert!(game.keywords(butcher).contains(Keywords::HASTE));
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: butcher });
    act(&mut game, Action::FinishAttackers);
    progress(&mut game, |g| {
        g.counter_count(butcher, CounterKind::PlusOne) == 1
    });
    let removal = put(&mut game, P, "Murder", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 2, 0, 0, 1];
    cast(&mut game, removal, Some(Target::Card(butcher)));
    progress(&mut game, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 17);
}

#[test]
fn enter_the_god_eternals_deals_four_gains_life_mills_and_amasses() {
    let mut game = scenario(P);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, P, "Enter the God-Eternals", Zone::Hand);
    let library_before = game.state.players[Q.index()].library.len();
    announce(&mut game, spell, &[Target::Card(victim), Target::Player(Q)]);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 24);
    assert_eq!(
        game.state.players[Q.index()].library.len(),
        library_before - 4
    );
    let army = game.controlled_token_ids(P).next().unwrap();
    assert_eq!(stats(&game, army), (4, 4));
    assert!(game.has_subtype(army, "Zombie") && game.has_subtype(army, "Army"));
}

#[test]
fn feather_exiles_her_controllers_targeting_spell_until_the_next_end_step() {
    let mut game = scenario(P);
    let feather = put(&mut game, P, "Feather, the Redeemed", Zone::Battlefield);
    assert!(game.keywords(feather).contains(Keywords::FLYING));
    let ours = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let no_return = put(&mut game, P, "Giant Growth", Zone::Hand);
    cast(&mut game, no_return, Some(Target::Card(theirs)));
    settle(&mut game);
    assert_eq!(game.object_view(no_return).zone, Zone::Graveyard);
    let returned = put(&mut game, P, "Giant Growth", Zone::Hand);
    cast(&mut game, returned, Some(Target::Card(ours)));
    settle(&mut game);
    assert_eq!(game.object_view(returned).zone, Zone::Exile);
    game.begin_step(Step::Main2);
    passes(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(returned).zone, Zone::Hand);
}

#[test]
fn invade_counts_graveyard_spells_and_overseer_amasses_and_protects_zombie_tokens() {
    let mut game = scenario(P);
    put(&mut game, P, "Opt", Zone::Graveyard);
    put(&mut game, P, "Shock", Zone::Graveyard);
    put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let invade = put(&mut game, P, "Invade the City", Zone::Hand);
    cast(&mut game, invade, None);
    settle(&mut game);
    let army = game.controlled_token_ids(P).next().unwrap();
    assert_eq!(stats(&game, army), (2, 2));
    let overseer = put(&mut game, P, "Gleaming Overseer", Zone::Hand);
    cast(&mut game, overseer, None);
    settle(&mut game);
    assert_eq!(stats(&game, army), (3, 3));
    assert!(
        game.keywords(army)
            .contains(Keywords::HEXPROOF.union(Keywords::MENACE))
    );
    assert!(!game.keywords(overseer).contains(Keywords::HEXPROOF));
}

#[test]
fn heartwarming_redemption_draws_one_more_than_discarded_and_gains_for_the_new_hand() {
    let mut game = scenario(P);
    let discard = put(&mut game, P, "Bear Cub", Zone::Hand);
    let second = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let spell = put(&mut game, P, "Heartwarming Redemption", Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    for card in [discard, second] {
        act(&mut game, Action::Discard { card });
    }
    settle(&mut game);
    for id in [discard, second] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 3);
    assert_eq!(game.state.players[P.index()].life, 23);
}

#[test]
fn huatli_uses_toughness_for_combat_damage_and_largest_toughness_for_life() {
    let mut game = scenario(P);
    let huatli = planeswalker(&mut game, P, "Huatli, the Sun's Heart");
    let ox = put(&mut game, P, "Giant Ox", Zone::Battlefield);
    assert_eq!(stats(&game, ox), (0, 6));
    activate(&mut game, huatli, 0, &[]);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 26);
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: ox });
    act(&mut game, Action::FinishAttackers);
    progress(&mut game, |g| g.state.players[Q.index()].life == 14);
}

#[test]
fn kaya_exiles_an_opposing_hexproof_creature() {
    let mut game = scenario(P);
    let kaya = planeswalker(&mut game, P, "Kaya, Bane of the Dead");
    let protected = put(&mut game, Q, "Wardscale Crocodile", Zone::Battlefield);
    assert!(game.keywords(protected).contains(Keywords::HEXPROOF));
    activate(&mut game, kaya, 0, &[Target::Card(protected)]);
    settle(&mut game);
    assert_eq!(game.object_view(protected).zone, Zone::Exile);
    assert_eq!(game.counter_count(kaya, CounterKind::Loyalty), 4);
}

#[test]
fn kiora_draws_for_an_actual_large_entry_and_untaps_any_permanent() {
    let mut game = scenario(P);
    let kiora = planeswalker(&mut game, P, "Kiora, Behemoth Beckoner");
    let creature = put(&mut game, P, "Primordial Wurm", Zone::Hand);
    let top = game.top_library_card(P).unwrap();
    cast(&mut game, creature, None);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    let land = put(&mut game, Q, "Island", Zone::Battlefield);
    game.tap_objects_as(Q, &[land]);
    activate(&mut game, kiora, 0, &[Target::Card(land)]);
    settle(&mut game);
    assert!(!game.object_view(land).tapped);
}

#[test]
fn leyline_prowler_can_tap_for_any_color_and_has_both_damage_keywords() {
    let mut game = scenario(P);
    let prowler = put(&mut game, P, "Leyline Prowler", Zone::Battlefield);
    assert!(
        game.keywords(prowler)
            .contains(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    );
    game.clear_step_mana(false, false);
    let production = [1, 0, 0, 0, 0, 0];
    choose(&mut game, |a| {
        matches!(a, Action::ActivateMana { card, production: paid, .. }
        if *card == prowler && *paid == production)
    });
    assert_eq!(game.state.players[P.index()].mana, production);
    assert!(game.object_view(prowler).tapped);
}

#[test]
fn mayhem_devil_triggers_when_an_opponent_sacrifices_a_land_to_pay_a_cost() {
    let mut game = scenario(Q);
    put(&mut game, P, "Mayhem Devil", Zone::Battlefield);
    let land = put(&mut game, Q, "Evolving Wilds", Zone::Battlefield);
    activate(&mut game, land, 0, &[]);
    progress(&mut game, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    assert_eq!(game.semantic_actor(), Some(P));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    progress(&mut game, |g| g.state.players[Q.index()].life == 19);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
}

#[test]
fn merfolk_skydiver_places_a_counter_on_entry_and_can_proliferate_it() {
    let mut game = scenario(P);
    let ally = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let merfolk = put(&mut game, P, "Merfolk Skydiver", Zone::Hand);
    cast(&mut game, merfolk, None);
    progress(&mut game, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert!(game.keywords(merfolk).contains(Keywords::FLYING));
    activate(&mut game, merfolk, 0, &[]);
    passes(&mut game);
    let object = game.object_ref(ally);
    act(&mut game, Action::ProliferatePermanent { object });
    act(&mut game, Action::FinishProliferate);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 2);
}

#[test]
fn nahiri_grants_first_strike_reduces_equip_and_spends_chosen_loyalty_on_damage() {
    let mut game = scenario(P);
    let nahiri = planeswalker(&mut game, P, "Nahiri, Storm of Stone");
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let equip = put(&mut game, P, "Short Bow", Zone::Battlefield);
    game.tap_objects_as(Q, &[enemy]);
    assert!(game.keywords(ally).contains(Keywords::FIRST_STRIKE));
    assert!(!game.keywords(enemy).contains(Keywords::FIRST_STRIKE));
    game.clear_step_mana(false, false);
    let choice = Action::AnnounceActivate {
        card: equip,
        ability: 0,
        counter_payment: Counters::default(),
    };
    assert!(game.legal_actions().contains(&choice));
    act(
        &mut game,
        Action::AnnounceActivate {
            card: nahiri,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, Action::ChooseSourceCounterAmount { amount: 3 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(nahiri, CounterKind::Loyalty), 3);
}

#[test]
fn neoform_uses_the_paid_creatures_mana_value_and_puts_an_entry_counter_on_the_found_card() {
    let mut game = scenario(P);
    let victim = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let match_card = put(&mut game, P, "Centaur Courser", Zone::Library);
    let incorrect = put(&mut game, P, "Hill Giant", Zone::Library);
    let spell = put(&mut game, P, "Neoform", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    let object = game.object_ref(victim);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    passes(&mut game);
    reject(&mut game, Action::ChooseSearch { card: incorrect });
    act(&mut game, Action::ChooseSearch { card: match_card });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert!(game.on_battlefield(match_card));
    assert_eq!(stats(&game, match_card), (4, 4));
}

#[test]
fn nicol_bolas_draws_exiles_and_checks_live_legendary_protection_at_last_loyalty() {
    let mut game = scenario(P);
    let bolas = planeswalker(&mut game, P, "Nicol Bolas, Dragon-God");
    let other = put(
        &mut game,
        P,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(other, CounterKind::Loyalty, 4);
    let art = put(&mut game, Q, "Mazemind Tome", Zone::Battlefield);
    let top = game.top_library_card(P).unwrap();
    let source = game.object_ref(bolas);
    assert!(game.legal_actions().iter().any(
        |a| matches!(a, Action::AnnounceInheritedAbility { source: id, .. } if *id == source)
    ));
    let mut ultimate = game.clone();
    activate(&mut game, bolas, 0, &[]);
    passes(&mut game);
    let object = game.object_ref(art);
    act(&mut game, Action::ChooseEffectObject { object });
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.object_view(art).zone, Zone::Exile);

    ultimate.add_counter(bolas, CounterKind::Loyalty, 4);
    activate(&mut ultimate, bolas, 2, &[]);
    settle(&mut ultimate);
    assert_eq!(ultimate.object_view(bolas).zone, Zone::Graveyard);
    assert_eq!(ultimate.outcome(), Some(Outcome::Winner(P)));
}

#[test]
fn niv_mizzet_reveals_and_takes_exactly_one_member_of_each_represented_pair() {
    let mut game = scenario(P);
    let rg = put(&mut game, P, "Living Twister", Zone::Library);
    let duplicate_rg = put(&mut game, P, "Domri's Ambush", Zone::Library);
    let uw = put(&mut game, P, "Elite Guardmage", Zone::Library);
    let single = put(&mut game, P, "Bear Cub", Zone::Library);
    let niv = put(&mut game, P, "Niv-Mizzet Reborn", Zone::Hand);
    cast(&mut game, niv, None);
    progress(&mut game, |g| g.observe(Q).library_selection.is_some());
    reject(&mut game, Action::SelectLibrary { card: single });
    act(&mut game, Action::SelectLibrary { card: rg });
    reject(&mut game, Action::SelectLibrary { card: duplicate_rg });
    finish_library_pick(&mut game, uw);
    settle(&mut game);
    for card in [rg, uw] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
        assert!(game.observe(Q).known_hand.contains(&game.object_ref(card)));
    }
    assert_eq!(game.object_view(duplicate_rg).zone, Zone::Library);
}

#[test]
fn oath_of_kaya_gains_life_on_entry_and_drains_once_for_the_attacked_walker() {
    let mut game = scenario(P);
    let creature = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let oath = put(&mut game, P, "Oath of Kaya", Zone::Hand);
    cast(&mut game, oath, None);
    progress(&mut game, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 23);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    let walker = planeswalker(&mut game, P, "Ajani, the Greathearted");
    let first = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.state.active = Q;
    game.state.priority = Q;
    begin_combat(&mut game);
    let defender = game.object_ref(walker);
    for card in [first, second] {
        act(&mut game, Action::AttackPlaneswalker { card, defender });
    }
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 25);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn pledge_of_unity_counts_only_current_controlled_creatures_for_counters_and_life() {
    let mut game = scenario(P);
    let one = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let two = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let opponent = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, P, "Pledge of Unity", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    for ally in [one, two] {
        assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    }
    assert_eq!(game.counter_count(opponent, CounterKind::PlusOne), 0);
    assert_eq!(game.state.players[P.index()].life, 22);
}

#[test]
fn rals_outburst_deals_damage_then_privately_puts_one_card_in_hand_and_one_in_graveyard() {
    let mut game = scenario(P);
    let rejected = put(&mut game, P, "Bear Cub", Zone::Library);
    let selected = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let spell = put(&mut game, P, "Ral's Outburst", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(Q)));
    passes(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 17);
    assert!(game.observe(Q).library_selection.is_none());
    finish_library_pick(&mut game, selected);
    settle(&mut game);
    assert_eq!(game.object_view(selected).zone, Zone::Hand);
    assert_eq!(game.object_view(rejected).zone, Zone::Graveyard);
}
