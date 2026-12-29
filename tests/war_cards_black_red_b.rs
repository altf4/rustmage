//! WAR card scenarios for linked objects, alternative payments, and loyalty.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn pay_open_costs(game: &mut Game) {
    for _ in 0..8 {
        match game.state.pending {
            Pending::CastCosts { .. } => choose(game, |action| {
                matches!(action, Action::ChooseCastCost { .. })
            }),
            Pending::PayCosts { .. } => pay(game),
            _ => return,
        }
    }
    panic!("announcement did not finish its costs");
}

fn cast_named(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, target);
    card
}

fn enters(game: &mut Game, name: &str) -> CardId {
    let card = cast_named(game, name, None);
    settle(game);
    card
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

fn activate(game: &mut Game, card: CardId, ability: u16, choice: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = choice {
        act(game, Action::ChooseTarget { target });
    }
}

fn walker(game: &mut Game, player: Player, name: &str, loyalty: u64) -> CardId {
    let card = put(game, player, name, Zone::Battlefield);
    game.add_counter(card, CounterKind::Loyalty, loyalty);
    card
}

fn declare(game: &mut Game, card: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

fn choose_object(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::ChooseEffectObject { object });
}

fn offered_cast(game: &mut Game, card: CardId, choice: Option<Target>) {
    let object = game.object_ref(card);
    act(
        game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    if let Some(target) = choice {
        act(game, Action::ChooseTarget { target });
    }
    pay_open_costs(game);
}

#[test]
fn aid_the_fallen_returns_either_type_or_both_chosen_cards() {
    for mode in [0, 1, 2] {
        let mut game = scenario(P);
        let creature = put(&mut game, P, "Bear Cub", Zone::Graveyard);
        let walker = put(&mut game, P, "Vivien, Arkbow Ranger", Zone::Graveyard);
        let spell = put(&mut game, P, "Aid the Fallen", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseMode { mode });
        if mode != 1 {
            target(&mut game, creature);
        }
        if mode != 0 {
            target(&mut game, walker);
        }
        pay_open_costs(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone == Zone::Hand, mode != 1);
        assert_eq!(game.object_view(walker).zone == Zone::Hand, mode != 0);
    }
}

#[test]
fn bolass_citadel_plays_its_top_by_paying_life_and_can_sacrifice_itself() {
    let mut game = scenario(P);
    let citadel = enters(&mut game, "Bolas's Citadel");
    let top = put(&mut game, P, "Bear Cub", Zone::Library);
    let others: Vec<_> = (0..8)
        .map(|_| put(&mut game, P, "Hill Giant", Zone::Battlefield))
        .collect();
    game.state.players[0].mana = [0; 6];
    assert!(game.observe(Q).known_library_top[0].is_none());
    act(
        &mut game,
        Action::AnnounceLibraryLife {
            card: top,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    pay_open_costs(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[0].life, 18);
    assert_eq!(game.object_view(top).zone, Zone::Battlefield);

    activate(&mut game, citadel, 0, None);
    for card in std::iter::once(citadel)
        .chain(std::iter::once(top))
        .chain(others)
    {
        let object = game.object_ref(card);
        act(&mut game, Action::ChooseAdditionalCost { object });
    }
    pay_open_costs(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(citadel).zone, Zone::Graveyard);
    assert_eq!(game.state.players[1].life, 10);
}

#[test]
fn command_the_dreadhorde_sums_legal_mana_values_before_simultaneous_entry() {
    let mut game = scenario(P);
    let bear = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let walker = put(&mut game, Q, "Chandra, Awakened Inferno", Zone::Graveyard);
    let stale = put(&mut game, Q, "Shivan Dragon", Zone::Graveyard);
    let command = put(&mut game, P, "Command the Dreadhorde", Zone::Hand);
    announce(&mut game, command, &[bear, walker, stale].map(Target::Card));
    game.move_object(stale, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.state.players[0].life, 12);
    for card in [bear, walker] {
        let view = game.object_view(card);
        assert_eq!(
            (view.zone, view.controller, view.tapped),
            (Zone::Battlefield, P, false)
        );
    }
    assert_eq!(game.object_view(stale).zone, Zone::Exile);
}

#[test]
fn deliver_unto_evil_leaves_the_opponents_exact_two_choices_in_the_graveyard() {
    let mut game = scenario(P);
    let cards =
        ["Bear Cub", "Shock", "Island"].map(|name| put(&mut game, P, name, Zone::Graveyard));
    let spell = put(&mut game, P, "Deliver Unto Evil", Zone::Hand);
    announce(&mut game, spell, &cards.map(Target::Card));
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    choose_object(&mut game, cards[0]);
    choose_object(&mut game, cards[2]);
    assert_eq!(game.object_view(cards[0]).zone, Zone::Graveyard);
    assert_eq!(game.object_view(cards[1]).zone, Zone::Hand);
    assert_eq!(game.object_view(cards[2]).zone, Zone::Graveyard);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
}

#[test]
fn eternal_taskmaster_enters_tapped_and_its_attack_payment_is_optional() {
    let mut game = scenario(P);
    let card = enters(&mut game, "Eternal Taskmaster");
    assert!(game.object_view(card).tapped);
    game.state.objects[card as usize].tapped = false;
    game.state.objects[card as usize].summoning_sick = false;
    let dead = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    declare(&mut game, card);
    target(&mut game, dead);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.object_view(dead).zone, Zone::Graveyard);
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    settle(&mut game);
    assert_eq!(game.object_view(dead).zone, Zone::Hand);
}

#[test]
fn finale_of_eternity_can_reanimate_without_targets_at_ten() {
    for x in [9, 10] {
        let mut game = scenario(P);
        game.state.players[0].mana[2] = 12;
        let card = put(&mut game, P, "Bear Cub", Zone::Graveyard);
        let finale = put(&mut game, P, "Finale of Eternity", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: finale });
        act(&mut game, Action::ChooseX { value: x });
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay_open_costs(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(card).zone == Zone::Battlefield, x == 10);
    }
}

#[test]
fn finale_of_promise_copies_only_the_spell_actually_cast_at_ten() {
    let mut game = scenario(P);
    game.state.players[0].mana[3] = 12;
    let shock = put(&mut game, P, "Shock", Zone::Graveyard);
    let draw = put(&mut game, P, "Divination", Zone::Graveyard);
    let finale = put(&mut game, P, "Finale of Promise", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: finale });
    act(&mut game, Action::ChooseX { value: 10 });
    target(&mut game, shock);
    target(&mut game, draw);
    pay_open_costs(&mut game);
    pass_pair(&mut game);
    offered_cast(&mut game, shock, Some(Target::Player(Q)));
    act(&mut game, Action::FinishResolutionCasts);
    for _ in 0..6 {
        let Some(next) = game.legal_actions().into_iter().find(|a| {
            matches!(
                a,
                Action::ChooseSpellCopyOrder { .. } | Action::FinishStackTargets
            )
        }) else {
            break;
        };
        act(&mut game, next);
    }
    assert_eq!(
        game.state.stack.iter().filter(|item| item.is_copy).count(),
        2
    );
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 14);
    assert_eq!(game.object_view(shock).zone, Zone::Exile);
    assert_eq!(game.object_view(draw).zone, Zone::Graveyard);
}

#[test]
fn bontu_draws_for_other_owned_sacrifices_and_can_tuck_after_leaving() {
    let mut game = scenario(P);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let creature = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let bontu = cast_named(&mut game, "God-Eternal Bontu", None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let own = game.object_ref(bontu);
    reject(&mut game, Action::Sacrifice { object: own });
    for card in [land, creature] {
        let object = game.object_ref(card);
        act(&mut game, Action::Sacrifice { object });
    }
    act(&mut game, Action::FinishEffectChoice);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 2);

    let before = game.state.players[0].library.len();
    game.move_object(bontu, Zone::Exile);
    game.prepare_triggers();
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.state.players[0].library[before - 2], bontu);
}

#[test]
fn kayas_ghostform_returns_its_exact_walker_from_exile() {
    let mut game = scenario(P);
    let walker = walker(&mut game, P, "Vivien, Arkbow Ranger", 7);
    let aura = cast_named(&mut game, "Kaya's Ghostform", Some(Target::Card(walker)));
    settle(&mut game);
    assert_eq!(
        game.state.objects[aura as usize].attached_to,
        Some(game.object_ref(walker))
    );
    game.move_object(walker, Zone::Exile);
    game.state_based_actions();
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
}

#[test]
fn ob_nixilis_punishes_each_actual_opponent_draw_even_when_the_creature_survives() {
    let mut game = scenario(P);
    let walker = enters(&mut game, "Ob Nixilis, the Hate-Twisted");
    let creature = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.state.objects[creature as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    activate(&mut game, walker, 0, Some(Target::Card(creature)));
    pay_open_costs(&mut game);
    pass_pair(&mut game);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.state.players[1].cards_drawn_this_turn, 2);
    assert_eq!(game.state.players[1].life, 18);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
}

#[test]
fn price_of_betrayal_removes_mixed_opponent_counters_up_to_five() {
    let mut game = scenario(P);
    game.state.players[1].add_player_counter(PlayerCounterKind::Poison, 2);
    game.state.players[1].add_player_counter(PlayerCounterKind::Energy, 4);
    cast_named(&mut game, "Price of Betrayal", Some(Target::Player(Q)));
    pass_pair(&mut game);
    for counter in [
        PlayerCounterKind::Poison,
        PlayerCounterKind::Energy,
        PlayerCounterKind::Energy,
    ] {
        act(&mut game, Action::SelectTargetPlayerCounter { counter });
    }
    act(&mut game, Action::FinishTargetCounterRemoval);
    assert_eq!(
        game.state.players[1]
            .player_counters()
            .get(PlayerCounterKind::Poison),
        1
    );
    assert_eq!(
        game.state.players[1]
            .player_counters()
            .get(PlayerCounterKind::Energy),
        2
    );
}

#[test]
fn spark_harvest_can_pay_its_additional_mana_when_no_creature_can_be_sacrificed() {
    let mut game = scenario(P);
    let victim = walker(&mut game, Q, "Vivien, Arkbow Ranger", 5);
    let spell = put(&mut game, P, "Spark Harvest", Zone::Hand);
    game.state.players[0].mana = [0, 0, 2, 0, 0, 3];
    act(&mut game, Action::AnnounceCast { card: spell });
    let mut routes: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter(|action| matches!(action, Action::ChooseSpellCost { .. }))
        .collect();
    assert_eq!(routes.len(), 1);
    act(&mut game, routes.pop().unwrap());
    target(&mut game, victim);
    pay_open_costs(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.state.players[0].mana, [0; 6]);
}

#[test]
fn spark_reaper_draws_and_gains_life_even_if_it_sacrifices_itself() {
    let mut game = scenario(P);
    let reaper = enters(&mut game, "Spark Reaper");
    activate(&mut game, reaper, 0, None);
    let object = game.object_ref(reaper);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay_open_costs(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(reaper).zone, Zone::Graveyard);
    assert_eq!(game.state.players[0].life, 21);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn elderspell_counts_destroyed_walkers_and_gives_twice_that_loyalty_to_one() {
    let mut game = scenario(P);
    let dead = walker(&mut game, Q, "Vivien, Arkbow Ranger", 3);
    let chosen = walker(&mut game, P, "Chandra, Awakened Inferno", 6);
    let immune = walker(&mut game, Q, "Mordenkainen", 6);
    game.state.objects[immune as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    let spell = put(&mut game, P, "The Elderspell", Zone::Hand);
    announce(&mut game, spell, &[dead, immune].map(Target::Card));
    pass_pair(&mut game);
    if matches!(game.state.pending, Pending::EffectChoice { .. }) {
        choose_object(&mut game, chosen);
    }
    assert_eq!(game.object_view(dead).zone, Zone::Graveyard);
    assert_eq!(game.object_view(immune).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(chosen, CounterKind::Loyalty), 8);
}

#[test]
fn fire_artisan_deals_the_loyalty_paid_even_when_the_cost_kills_her() {
    let mut game = scenario(P);
    let chandra = walker(&mut game, P, "Chandra, Fire Artisan", 7);
    let mut plus = game.clone();
    let land = put(&mut plus, P, "Mountain", Zone::Library);
    activate(&mut plus, chandra, 0, None);
    pay_open_costs(&mut plus);
    settle(&mut plus);
    let permissions = plus.observe(P).exile_permissions;
    assert_eq!(permissions.len(), 1);
    assert_eq!(permissions[0].object, plus.object_ref(land));
    assert_eq!(
        permissions[0].expiry,
        ExilePlayExpiry::Turn(plus.state.turn)
    );
    let mut later = plus.clone();
    later.finish_cleanup();
    assert!(later.observe(P).exile_permissions.is_empty());
    act(&mut plus, Action::PlayLand { card: land });
    assert_eq!(plus.object_view(land).zone, Zone::Battlefield);

    activate(&mut game, chandra, 1, None);
    pay_open_costs(&mut game);
    assert_eq!(game.object_view(chandra).zone, Zone::Graveyard);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 13);
    assert_eq!(game.state.players[0].library.len(), 1);
    let grants = game.observe(P).exile_permissions;
    assert_eq!(grants.len(), 7);
    assert!(grants.iter().all(|grant| grant.player == P
        && grant.expiry == ExilePlayExpiry::Turn(game.state.turn)
        && !grant.cast_only
        && !grant.without_paying_mana_cost));
}

#[test]
fn ilharg_puts_a_creature_in_attacking_and_returns_that_incarnation_at_end_step() {
    let mut game = scenario(P);
    let ilharg = put(&mut game, P, "Ilharg, the Raze-Boar", Zone::Battlefield);
    let creature = put(&mut game, P, "Bear Cub", Zone::Hand);
    declare(&mut game, ilharg);
    pass_pair(&mut game);
    let object = game.object_ref(creature);
    act(&mut game, Action::PutHandCreature { object });
    if matches!(game.state.pending, Pending::Mobilize { .. }) {
        act(
            &mut game,
            Action::ChooseMobilizeDefender {
                defender: CombatDefender::Player(Q),
            },
        );
    }
    settle(&mut game);
    let entered = game.object_view(creature);
    assert!(entered.attacking && entered.tapped);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
}

#[test]
fn firemage_boosts_other_red_sources_but_not_her_own_loyalty_ability() {
    let mut game = scenario(P);
    let jaya = enters(&mut game, "Jaya, Venerated Firemage");
    cast_named(&mut game, "Shock", Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 17);
    activate(&mut game, jaya, 0, Some(Target::Player(Q)));
    pay_open_costs(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 15);
}

#[test]
fn neheb_turns_exact_combat_discards_into_cards_and_turn_retained_red() {
    let mut game = scenario(P);
    game.state.players[0].mana = [0; 6];
    let neheb = put(
        &mut game,
        P,
        "Neheb, Dreadhorde Champion",
        Zone::Battlefield,
    );
    let discard = put(&mut game, P, "Bear Cub", Zone::Hand);
    declare(&mut game, neheb);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: discard });
    act(&mut game, Action::DeclineEffectPayment);
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[0].mana, [0, 0, 0, 1, 0, 0]);
    assert_eq!(game.observe(P).mana_lots[0].retention, ManaRetention::Turn);
}

#[test]
fn sarkhan_makes_a_dragon_then_animates_its_exact_controlled_walker_cohort() {
    let mut game = scenario(P);
    let sarkhan = enters(&mut game, "Sarkhan the Masterless");
    let other = walker(&mut game, P, "Vivien, Arkbow Ranger", 5);
    let enemy = walker(&mut game, Q, "Mordenkainen", 5);
    let mut animation = game.clone();
    activate(&mut game, sarkhan, 1, None);
    pay_open_costs(&mut game);
    settle(&mut game);
    let dragon = game.controlled_token_ids(P).next().unwrap();
    assert!(game.has_subtype(dragon, "Dragon"));
    assert_eq!(stats(&game, dragon), (4, 4));
    assert!(game.keywords(dragon).contains(Keywords::FLYING));

    activate(&mut animation, sarkhan, 0, None);
    pay_open_costs(&mut animation);
    settle(&mut animation);
    assert_eq!(stats(&animation, other), (4, 4));
    assert!(animation.is_creature(sarkhan));
    assert!(animation.has_subtype(other, "Dragon"));
    assert!(!animation.is_creature(enemy));
    assert_eq!(animation.counter_count(other, CounterKind::Loyalty), 5);
}

#[test]
fn tibalt_blocks_enemy_life_gain_and_creates_a_death_damage_devil() {
    let mut game = scenario(P);
    let tibalt = enters(&mut game, "Tibalt, Rakish Instigator");
    game.gain_life(Q, 3);
    assert_eq!(game.state.players[1].life, 20);
    activate(&mut game, tibalt, 0, None);
    pay_open_costs(&mut game);
    settle(&mut game);
    let devil = game.controlled_token_ids(P).next().unwrap();
    assert!(game.has_subtype(devil, "Devil"));
    game.move_object(devil, Zone::Graveyard);
    game.prepare_triggers();
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 19);
}

#[test]
fn arcanist_casts_a_legal_graveyard_spell_and_exiles_it() {
    let mut game = scenario(P);
    let arcanist = put(&mut game, P, "Dreadhorde Arcanist", Zone::Battlefield);
    let shock = put(&mut game, P, "Shock", Zone::Graveyard);
    let expensive = put(&mut game, P, "Divination", Zone::Graveyard);
    declare(&mut game, arcanist);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(expensive),
        },
    );
    target(&mut game, shock);
    pass_pair(&mut game);
    offered_cast(&mut game, shock, Some(Target::Player(Q)));
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.object_view(shock).zone, Zone::Exile);
    assert_eq!(game.state.players[1].life, 18);
}

#[test]
fn devouring_hellion_can_devour_a_creature_and_a_planeswalker_as_it_enters() {
    let mut game = scenario(P);
    let creature = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let own = walker(&mut game, P, "Vivien, Arkbow Ranger", 5);
    let foe = walker(&mut game, Q, "Mordenkainen", 5);
    let hellion = cast_named(&mut game, "Devouring Hellion", None);
    pass_pair(&mut game);
    let object = game.object_ref(foe);
    reject(&mut game, Action::ChooseEntryDevour { object });
    for card in [creature, own] {
        let object = game.object_ref(card);
        act(&mut game, Action::ChooseEntryDevour { object });
    }
    if game.legal_actions().contains(&Action::FinishEntryDevour) {
        act(&mut game, Action::FinishEntryDevour);
    }
    assert_eq!(game.counter_count(hellion, CounterKind::PlusOne), 4);
    assert_eq!(game.object_view(hellion).zone, Zone::Battlefield);
}

#[test]
fn krenko_counts_its_power_after_the_attack_counter() {
    let mut game = scenario(P);
    let krenko = put(
        &mut game,
        P,
        "Krenko, Tin Street Kingpin",
        Zone::Battlefield,
    );
    game.add_counter(krenko, CounterKind::PlusOne, 1);
    declare(&mut game, krenko);
    settle(&mut game);
    assert_eq!(stats(&game, krenko), (3, 4));
    assert_eq!(
        game.controlled_token_ids(P)
            .filter(|&id| game.has_subtype(id, "Goblin"))
            .count(),
        3
    );
}

#[test]
fn mizzium_tank_animates_without_resetting_already_modified_power() {
    let mut game = scenario(P);
    let tank = enters(&mut game, "Mizzium Tank");
    assert!(!game.is_creature(tank));
    for power in [4, 5] {
        cast_named(&mut game, "Opt", None);
        pass_pair(&mut game);
        assert!(game.is_creature(tank));
        assert_eq!(stats(&game, tank).0, power);
        pass_pair(&mut game);
        choose(&mut game, |action| {
            matches!(
                action,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Top,
                    ..
                }
            )
        });
        settle(&mut game);
    }
    game.begin_step(Step::End);
    pass_pair(&mut game);
    assert!(!game.is_creature(tank));
}
