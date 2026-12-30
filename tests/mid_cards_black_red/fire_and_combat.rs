use super::*;

fn modal(g: &mut Game, p: Player, name: &str, mode: u16, target: Option<Target>) -> CardId {
    let card = put(g, p, name, Zone::Hand);
    act(g, Action::AnnounceCast { card });
    act(g, Action::ChooseMode { mode });
    if let Some(target) = target {
        choose_target(g, target);
    }
    costs(g, &[]);
    card
}
fn xspell(g: &mut Game, p: Player, name: &str, x: u32, target: Target) -> CardId {
    let card = put(g, p, name, Zone::Hand);
    act(g, Action::AnnounceCast { card });
    act(g, Action::ChooseX { value: x });
    choose_target(g, target);
    pay(g);
    card
}
fn scry(g: &mut Game, p: Player, amount: usize) {
    assert!(g.observe(p.other()).library_choice.is_none());
    let remaining = g.observe(p).library_choice.unwrap().remaining;
    assert_eq!(remaining.len(), amount);
    for card in remaining {
        act(
            g,
            Action::ArrangeLibrary {
                card: card.id,
                destination: LibraryDestination::Bottom,
            },
        );
    }
    settle(g);
}

#[test]
fn bloodline_culling_and_olivias_ambush_apply_their_exact_modifiers() {
    let p = Player::P1;
    let mut g = scenario(p);
    let giant = put(&mut g, p, "Gigantosaurus", Zone::Battlefield);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    for who in [p, p.other()] {
        g.create_tokens(who, Card::from_catalogue_id(8111), 1, false);
    }
    let mut targeted = g.clone();
    modal(
        &mut targeted,
        p,
        "Bloodline Culling",
        0,
        Some(Target::Card(giant)),
    );
    settle(&mut targeted);
    assert_eq!(stats(&targeted, giant), (5, 5));
    modal(&mut g, p, "Bloodline Culling", 1, None);
    settle(&mut g);
    for who in [p, p.other()] {
        assert!(tokens(&g, who, 8111).is_empty());
    }
    assert_eq!(stats(&g, bear), (2, 2));
    cast_named(
        &mut g,
        p,
        "Olivia's Midnight Ambush",
        Some(Target::Card(giant)),
    );
    let mut night = g.clone();
    night.become_day_night(DayNight::Night);
    settle(&mut night);
    assert_eq!(night.object_view(giant).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, giant), (8, 8));
}

#[test]
fn burn_down_the_house_damages_both_sides_or_creates_hasty_devils() {
    let p = Player::P0;
    let mut g = scenario(p);
    let small = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let big = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
    let walker = put(
        &mut g,
        p.other(),
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    g.add_counter(walker, CounterKind::Loyalty, 8);
    let loyalty = g.counter_count(walker, CounterKind::Loyalty);
    let mut sweep = g.clone();
    modal(&mut sweep, p, "Burn Down the House", 0, None);
    settle(&mut sweep);
    assert_eq!(
        (
            sweep.object_view(small).zone,
            sweep.object_view(big).damage,
            sweep.counter_count(walker, CounterKind::Loyalty)
        ),
        (Zone::Graveyard, 5, loyalty - 5)
    );
    assert_eq!(life(&sweep, p.other()), 20);
    modal(&mut g, p, "Burn Down the House", 1, None);
    settle(&mut g);
    let devils = tokens(&g, p, 7236);
    assert_eq!(devils.len(), 3);
    for &id in &devils {
        assert!(g.keywords(id).contains(Keywords::HASTE));
        assert_eq!(stats(&g, id), (1, 1));
    }
    g.move_object(devils[0], Zone::Graveyard);
    g.prepare_triggers();
    choose_target(&mut g, Target::Player(p.other()));
    settle(&mut g);
    assert_eq!(life(&g, p.other()), 19);
    g.finish_cleanup();
    assert!(!g.keywords(devils[1]).contains(Keywords::HASTE));
}

#[test]
fn burn_the_accursed_and_neonates_rush_use_the_targets_controller() {
    let p = Player::P1;
    let mut g = scenario(p);
    let big = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
    cast_named(&mut g, p, "Burn the Accursed", Some(Target::Card(big)));
    settle(&mut g);
    assert_eq!((g.object_view(big).damage, life(&g, p.other())), (5, 18));
    assert_eq!(g.move_object(big, Zone::Graveyard).destination, Zone::Exile);
    for vampire in [false, true] {
        let mut g = scenario(p);
        let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        if vampire {
            put(&mut g, p, "Firdoch Core", Zone::Battlefield);
        }
        cast_named(&mut g, p, "Neonate's Rush", Some(Target::Card(bear)));
        let paid: u32 = g
            .state
            .stack
            .last()
            .unwrap()
            .cast
            .unwrap()
            .payment
            .into_iter()
            .sum();
        assert_eq!(paid, if vampire { 2 } else { 3 });
        g.record_control(g.object_ref(bear), p, None);
        settle(&mut g);
        assert_eq!(
            (life(&g, p), g.object_view(bear).damage, g.hand_count(p)),
            (19, 1, 1)
        );
    }
}

#[test]
fn pyre_and_raze_offer_only_targets_and_effects_from_the_chosen_mode() {
    let p = Player::P0;
    let mut g = scenario(p);
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let mut burn = g.clone();
    modal(&mut burn, p, "Cathartic Pyre", 0, Some(Target::Card(giant)));
    settle(&mut burn);
    assert_eq!(burn.object_view(giant).zone, Zone::Graveyard);
    let a = put(&mut g, p, "Hill Giant", Zone::Hand);
    let b = put(&mut g, p, "Mountain", Zone::Hand);
    modal(&mut g, p, "Cathartic Pyre", 1, None);
    pair(&mut g);
    for card in [a, b] {
        act(&mut g, Action::Discard { card });
    }
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
    let boots = put(&mut g, p.other(), "Swiftfoot Boots", Zone::Battlefield);
    modal(&mut g, p, "Raze the Effigy", 0, Some(Target::Card(boots)));
    settle(&mut g);
    assert_eq!(g.object_view(boots).zone, Zone::Graveyard);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    attack(&mut g, &[bear]);
    let card = put(&mut g, p, "Raze the Effigy", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    act(&mut g, Action::ChooseMode { mode: 1 });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    choose_target(&mut g, Target::Card(bear));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, bear), (4, 4));
}

#[test]
fn shaken_faith_counts_casts_and_copies_by_the_enchanted_player() {
    let p = Player::P1;
    let mut g = scenario(p);
    let curse = cast_named(
        &mut g,
        p,
        "Curse of Shaken Faith",
        Some(Target::Player(p.other())),
    );
    settle(&mut g);
    assert_eq!(g.object_view(curse).attached_to_player, Some(p.other()));
    g.state.active = p.other();
    g.state.priority = p.other();
    modal(&mut g, p.other(), "Twinferno", 0, None);
    settle(&mut g);
    assert_eq!(life(&g, p.other()), 20);
    cast_named(&mut g, p.other(), "Divination", None);
    resolve(&mut g);
    assert_eq!((life(&g, p.other()), g.hand_count(p.other())), (16, 4));
}

fn pay_clause(g: &mut Game, clause: CastCostClause, material: Option<CardId>) {
    if g.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(g, Action::BeginOrderedCosts);
    }
    let idx = g
        .state
        .announcing
        .as_ref()
        .unwrap()
        .cast_costs
        .as_ref()
        .unwrap()
        .clauses
        .iter()
        .position(|row| !row.paid && row.clause == clause)
        .unwrap();
    act(g, Action::ChooseCastCost { clause: idx as u16 });
    if let Some(card) = material {
        let object = g.object_ref(card);
        act(g, Action::ChooseAdditionalCost { object });
    } else {
        pay(g);
    }
}
#[test]
fn pit_fighter_and_foragers_pay_discard_costs_and_check_opposing_life_loss() {
    let p = Player::P0;
    let mut g = scenario(p);
    let pit = put(&mut g, p, "Falkenrath Pit Fighter", Zone::Battlefield);
    let discard = put(&mut g, p, "Forest", Zone::Hand);
    reject(&mut g, activation(pit, 0));
    cast_named(&mut g, p, "Shock", Some(Target::Player(p.other())));
    settle(&mut g);
    act(&mut g, activation(pit, 0));
    pay_clause(&mut g, CastCostClause::OriginDiscard(None), Some(discard));
    pay_clause(&mut g, CastCostClause::Additional, Some(pit));
    pay_clause(&mut g, CastCostClause::Mana, None);
    settle(&mut g);
    assert_eq!(
        (
            g.object_view(discard).zone,
            g.object_view(pit).zone,
            g.hand_count(p)
        ),
        (Zone::Graveyard, Zone::Graveyard, 2)
    );
    let foragers = cast_named(&mut g, p, "Famished Foragers", None);
    let before = g.state.players[p.index()].mana[3];
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana[3], before + 3);
    let mut empty = g.clone();
    let hand: Vec<_> = empty
        .observe(p)
        .objects
        .into_iter()
        .filter(|object| object.owner == p && object.zone == Zone::Hand)
        .map(|object| object.id)
        .collect();
    for id in hand {
        empty.move_object(id, Zone::Library);
    }
    reject(&mut empty, activation(foragers, 0));
    let payment = put(&mut g, p, "Island", Zone::Hand);
    act(&mut g, activation(foragers, 0));
    costs(&mut g, &[payment]);
    settle(&mut g);
    assert_eq!(
        (g.hand_count(p), g.object_view(payment).zone),
        (3, Zone::Graveyard)
    );
}

#[test]
fn light_up_the_night_spends_loyalty_and_bonuses_only_creatures_and_walkers() {
    let p = Player::P1;
    let mut g = scenario(p);
    let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let fire = xspell(&mut g, p, "Light Up the Night", 0, Target::Card(foe));
    settle(&mut g);
    assert_eq!(g.object_view(foe).damage, 1);
    g.create_tokens(p.other(), Card::from_catalogue_id(8111), 1, false);
    let zombie = tokens(&g, p.other(), 8111)[0];
    xspell(&mut g, p, "Light Up the Night", 0, Target::Card(zombie));
    settle(&mut g);
    assert_eq!(g.object_view(zombie).damage, 1);
    reject(&mut g, Action::AnnounceFlashback { card: fire });
    let a = put(&mut g, p, "Ajani, Caller of the Pride", Zone::Battlefield);
    let b = put(&mut g, p, "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(a, CounterKind::Loyalty, 3);
    g.add_counter(b, CounterKind::Loyalty, 3);
    let start = (
        g.counter_count(a, CounterKind::Loyalty),
        g.counter_count(b, CounterKind::Loyalty),
    );
    act(&mut g, Action::AnnounceFlashback { card: fire });
    reject(&mut g, Action::ChooseX { value: 0 });
    act(&mut g, Action::ChooseX { value: 3 });
    choose_target(&mut g, Target::Player(p.other()));
    for id in [a, b, b] {
        let object = g.object_ref(id);
        act(
            &mut g,
            Action::ChooseCreatureCounterCost {
                object,
                counter: CounterKind::Loyalty,
            },
        );
    }
    pay(&mut g);
    let paid: u32 = g
        .state
        .stack
        .last()
        .unwrap()
        .cast
        .unwrap()
        .payment
        .into_iter()
        .sum();
    assert_eq!(paid, 4);
    settle(&mut g);
    assert_eq!(
        (
            g.counter_count(a, CounterKind::Loyalty),
            g.counter_count(b, CounterKind::Loyalty)
        ),
        (start.0 - 1, start.1 - 2)
    );
    assert_eq!(
        (g.object_view(fire).zone, life(&g, p.other())),
        (Zone::Exile, 17)
    );
}

#[test]
fn lunar_frenzy_and_moonragers_slash_report_the_paid_amount_and_night_discount() {
    let p = Player::P0;
    for night in [false, true] {
        let mut g = scenario(p);
        if night {
            g.become_day_night(DayNight::Night);
        }
        let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        xspell(&mut g, p, "Lunar Frenzy", 3, Target::Card(bear));
        settle(&mut g);
        assert_eq!(stats(&g, bear), (5, 2));
        assert!(
            g.keywords(bear)
                .contains(Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE))
        );
        cast_named(
            &mut g,
            p,
            "Moonrager's Slash",
            Some(Target::Player(p.other())),
        );
        let total: u32 = g
            .state
            .stack
            .last()
            .unwrap()
            .cast
            .unwrap()
            .payment
            .into_iter()
            .sum();
        assert_eq!(total, if night { 1 } else { 3 });
        settle(&mut g);
        assert_eq!(life(&g, p.other()), 17);
    }
}

#[test]
fn moonveil_regent_draws_for_spell_colors_and_dies_using_current_permanent_colors() {
    let p = Player::P1;
    let mut g = scenario(p);
    let dragon = put(&mut g, p, "Moonveil Regent", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Hand);
    cast_named(&mut g, p, "Gold-Forged Thopteryx", None);
    pair(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(land).zone, Zone::Hand);
    act(&mut g, Action::ChooseOptional { accept: true });
    act(&mut g, Action::Discard { card: land });
    settle(&mut g);
    assert_eq!(
        (g.object_view(land).zone, g.hand_count(p)),
        (Zone::Graveyard, 2)
    );
    g.move_object(dragon, Zone::Graveyard);
    g.prepare_triggers();
    choose_target(&mut g, Target::Player(p.other()));
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    settle(&mut g);
    assert_eq!(life(&g, p.other()), 17);
}

#[test]
fn packs_betrayal_and_play_with_fire_scry_only_after_their_qualifying_effect() {
    let p = Player::P0;
    let mut g = scenario(p);
    let wolf = put(&mut g, p.other(), "Lambholt Harrier", Zone::Battlefield);
    g.state.objects[wolf as usize].tapped = true;
    cast_named(&mut g, p, "Pack's Betrayal", Some(Target::Card(wolf)));
    pair(&mut g);
    assert_eq!(g.object_view(wolf).controller, p);
    assert!(!g.object_view(wolf).tapped);
    assert!(g.keywords(wolf).contains(Keywords::HASTE));
    scry(&mut g, p, 2);
    let big = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    cast_named(&mut g, p, "Play with Fire", Some(Target::Card(big)));
    settle(&mut g);
    assert_eq!(g.object_view(big).damage, 2);
    cast_named(&mut g, p, "Play with Fire", Some(Target::Player(p.other())));
    pair(&mut g);
    assert_eq!(life(&g, p.other()), 18);
    scry(&mut g, p, 1);
    g.finish_cleanup();
    assert_eq!(g.object_view(wolf).controller, p.other());
}

#[test]
fn purifying_dragon_burns_only_a_defending_creature_and_checks_its_zombie_type() {
    let p = Player::P1;
    let mut g = scenario(p);
    let dragon = put(&mut g, p, "Purifying Dragon", Zone::Battlefield);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let zombie = put(&mut g, p.other(), "Siege Zombie", Zone::Battlefield);
    attack(&mut g, &[dragon]);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(dragon),
        },
    );
    let mut ordinary = g.clone();
    choose_target(&mut ordinary, Target::Card(bear));
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(bear).damage, 1);
    choose_target(&mut g, Target::Card(zombie));
    settle(&mut g);
    assert_eq!(g.object_view(zombie).zone, Zone::Graveyard);
}
