use super::*;
use crate::support::{act, cast, choose, pay, put, reject, scenario, settle};
use rustmage::{Card, CastCostClause, CounterKind, Keywords, Zone};

fn next_own_turn(game: &mut Game, p: Player) {
    next_main(game, p.other());
    next_main(game, p);
}

#[test]
fn grand_master_searches_the_named_monk_and_turns_into_a_dragon_as_the_fourth_cost_is_paid() {
    let p = Player::P0;
    let mut game = scenario(p);
    let master = put(&mut game, p, "Grand Master of Flowers", Zone::Hand);
    let monk = put(&mut game, p, "Monk of the Open Hand", Zone::Graveyard);
    let decoy = put(&mut game, p, "Half-Elf Monk", Zone::Graveyard);
    let invalid = put(&mut game, p, "Blink Dog", Zone::Battlefield);
    let stopped = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let allowed = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut game, master, None);
    settle(&mut game);
    assert_eq!(
        visible(&game, p, master).counters.get(CounterKind::Loyalty),
        3
    );
    act(&mut game, activate(master, 0));
    reject(&mut game, target(invalid));
    act(&mut game, target(stopped));
    finish_announcement(&mut game);
    settle(&mut game);
    reject(&mut game, activate(master, 1));
    next_main(&mut game, p.other());
    advance_to(&mut game, &Action::Attack { card: allowed });
    reject(&mut game, Action::Attack { card: stopped });
    next_main(&mut game, p);
    act(&mut game, activate(master, 1));
    finish_announcement(&mut game);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    reject(&mut game, Action::FinishSearch);
    reject(&mut game, Action::ChooseSearch { card: decoy });
    act(&mut game, Action::ChooseSearch { card: monk });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(visible(&game, p, monk).zone, Zone::Hand);
    for paid in 6..=7 {
        next_own_turn(&mut game, p);
        act(&mut game, activate(master, 0));
        act(&mut game, target(stopped));
        finish_announcement(&mut game);
        let form = visible(&game, p, master);
        assert_eq!(form.counters.get(CounterKind::Loyalty), paid);
        assert!(!game.observe(p).stack.is_empty());
        if paid == 7 {
            assert_eq!((form.kinds, form.power, form.toughness), (1, 7, 7));
            assert!(form.has_subtype("Dragon") && form.has_subtype("God"));
            assert!(form.keywords.contains(Keywords::FLYING));
            assert!(form.keywords.contains(Keywords::INDESTRUCTIBLE));
        } else {
            assert_eq!(form.kinds & 1, 0);
        }
        settle(&mut game);
    }
}

#[test]
fn mordenkainens_dog_changes_size_with_the_hand_and_the_ultimate_exchanges_without_drawing() {
    let p = Player::P1;
    let mut root = scenario(p);
    let walker = put(&mut root, p, "Mordenkainen", Zone::Hand);
    let shock = put(&mut root, p, "Shock", Zone::Hand);
    put(&mut root, p, "Hill Giant", Zone::Hand);
    for _ in 0..8 {
        put(&mut root, p, "Island", Zone::Library);
    }
    cast(&mut root, walker, None);
    settle(&mut root);
    assert_eq!(
        visible(&root, p, walker).counters.get(CounterKind::Loyalty),
        5
    );
    reject(&mut root, activate(walker, 2));
    let mut dog_game = root.clone();
    act(&mut dog_game, activate(walker, 1));
    finish_announcement(&mut dog_game);
    settle(&mut dog_game);
    let dog = dog_game
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.zone == Zone::Battlefield && o.card == Card::from_catalogue_id(8681))
        .unwrap();
    assert_eq!((dog.power, dog.toughness), (4, 4));
    cast(&mut dog_game, shock, Some(Target::Player(p.other())));
    assert_eq!(visible(&dog_game, p, dog.id).power, 2);
    settle(&mut dog_game);
    next_own_turn(&mut dog_game, p);
    assert_eq!(visible(&dog_game, p, dog.id).toughness, 4);
    for _ in 0..3 {
        let before = root.observe(p).players[p.index()].clone();
        act(&mut root, activate(walker, 0));
        finish_announcement(&mut root);
        pass_pair(&mut root);
        let after_draw = &root.observe(p).players[p.index()];
        assert_eq!(
            after_draw.cards_drawn_this_turn,
            before.cards_drawn_this_turn + 2
        );
        assert_eq!(after_draw.hand_count, before.hand_count + 2);
        assert_eq!(root.actor(), Some(p));
        choose(&mut root, |a| matches!(a, Action::BottomHandCard { .. }));
        settle(&mut root);
        assert_eq!(
            root.observe(p).players[p.index()].hand_count,
            before.hand_count + 1
        );
        next_own_turn(&mut root, p);
    }
    let before = root.observe(p);
    let old_hand: Vec<_> = before
        .objects
        .iter()
        .filter(|o| o.owner == p && o.zone == Zone::Hand)
        .map(|o| o.id)
        .collect();
    assert!(!old_hand.is_empty());
    act(&mut root, activate(walker, 2));
    finish_announcement(&mut root);
    settle(&mut root);
    let after = root.observe(p);
    let old = &before.players[p.index()];
    let new = &after.players[p.index()];
    assert_eq!(
        (new.library_count, new.hand_count),
        (old.hand_count, old.library_count)
    );
    assert_eq!(new.cards_drawn_this_turn, old.cards_drawn_this_turn);
    assert!(
        after
            .objects
            .iter()
            .all(|o| o.zone != Zone::Hand || !old_hand.contains(&o.id))
    );
    assert!(new.no_maximum_hand_size);
}

#[test]
fn demilichs_blue_discount_counts_only_its_casters_actual_instants_and_sorceries() {
    let p = Player::P0;
    for discounted in 0..=4_u32 {
        let mut game = scenario(p);
        let lich = put(&mut game, p, "Demilich", Zone::Hand);
        let foreign = put(&mut game, p.other(), "Shock", Zone::Hand);
        let permanent = put(&mut game, p, "Grizzly Bears", Zone::Hand);
        cast(&mut game, permanent, None);
        settle(&mut game);
        act(&mut game, Action::Pass);
        cast(&mut game, foreign, Some(Target::Player(p)));
        settle(&mut game);
        for _ in 0..discounted {
            let spell = put(&mut game, p, "Shock", Zone::Hand);
            cast(&mut game, spell, Some(Target::Player(p.other())));
            settle(&mut game);
        }
        let before = game.observe(p).players[p.index()].mana;
        cast(&mut game, lich, None);
        let after = game.observe(p).players[p.index()].mana;
        assert_eq!(before[1] - after[1], 4 - discounted);
        assert_eq!(
            before.iter().sum::<u32>() - after.iter().sum::<u32>(),
            4 - discounted
        );
        settle(&mut game);
        assert_eq!(visible(&game, p, lich).zone, Zone::Battlefield);
    }
}

#[test]
fn four_exact_graveyard_cards_pay_for_demilich_and_its_attacking_copy_still_costs_mana() {
    let p = Player::P1;
    let mut game = scenario(p);
    let lich = put(&mut game, p, "Demilich", Zone::Graveyard);
    let wrong = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let foreign = put(&mut game, p.other(), "Shock", Zone::Graveyard);
    let first = ["Shock", "Unsummon", "Divination"].map(|n| put(&mut game, p, n, Zone::Graveyard));
    let route = Action::AnnounceGraveyardAdditionalCosts { card: lich };
    reject(&mut game, route.clone());
    let fourth = put(&mut game, p, "Negate", Zone::Graveyard);
    act(&mut game, route);
    act(&mut game, Action::BeginOrderedCosts);
    super::artifacts::cost_clause(&mut game, CastCostClause::Additional);
    for id in [lich, wrong, foreign] {
        let select = Action::ChooseAdditionalCost {
            object: visible(&game, p, id).reference,
        };
        reject(&mut game, select);
    }
    for id in first.into_iter().chain([fourth]) {
        let select = Action::ChooseAdditionalCost {
            object: visible(&game, p, id).reference,
        };
        act(&mut game, select);
    }
    super::artifacts::cost_clause(&mut game, CastCostClause::Mana);
    pay(&mut game);
    settle(&mut game);
    for id in first.into_iter().chain([fourth]) {
        assert_eq!(visible(&game, p, id).zone, Zone::Exile);
    }
    let original = put(&mut game, p, "Lightning Strike", Zone::Graveyard);
    let mana = [0, 1].map(|_| put(&mut game, p, "Mountain", Zone::Battlefield));
    next_own_turn(&mut game, p);
    attack(&mut game, &[lich]);
    reject(&mut game, target(foreign));
    reject(&mut game, target(wrong));
    let mut no_target = game.clone();
    act(&mut no_target, Action::FinishTargets);
    settle(&mut no_target);
    assert_eq!(visible(&no_target, p, original).zone, Zone::Graveyard);
    act(&mut game, target(original));
    for card in mana {
        act(&mut game, Action::TapMana { card });
    }
    pass_pair(&mut game);
    assert_eq!(visible(&game, p, original).zone, Zone::Exile);
    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    settle(&mut decline);
    assert_eq!(visible(&decline, p, original).zone, Zone::Exile);
    choose(&mut game, |a| {
        matches!(a, Action::CastExiledDuringResolution { .. })
    });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    finish_announcement(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.observe(p).players[p.index()].mana, [0; 6]);
    assert_eq!(game.observe(p).players[p.other().index()].life, 17);
}
