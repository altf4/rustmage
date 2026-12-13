use crate::interoperability::{finish_resolution, take};
use crate::observed::{attackers, pass_pair, reach, staged, target, tokens};
use crate::support::{cast, put, reject, scenario};
use rustmage_core::{cards::*, engine::*};

fn pay_level(game: &mut Game, class: CardId, ability: u16, payment: [u32; 6]) {
    take(
        game,
        Action::AnnounceActivate {
            card: class,
            ability,
            counter_payment: Counters::default(),
        },
    );
    take(game, Action::PayCosts { payment });
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        take(game, Action::FinishTargets);
    }
}

fn main_priority(game: &mut Game, active: Player, priority: Player) {
    reach(game, |v| {
        v.active == active
            && v.viewer == priority
            && v.step == Step::Main1
            && v.decision == "priority"
            && v.stack.is_empty()
    });
}

fn known_top(game: &Game, viewer: Player, owner: Player) -> Option<ObjectRef> {
    game.observe(viewer).known_library_top[owner.index()].map(|known| known.object)
}

#[test]
fn ranger_creates_its_wolf_then_levels_into_one_counter_per_attack_declaration() {
    let p = Player::P0;
    let mut game = scenario(p);
    let class = staged(&mut game, p, 8621, Zone::Hand);
    let first = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut game, class, None);
    pass_pair(&mut game);
    let entry = game.observe(p);
    assert_eq!(entry.stack.len(), 1);
    assert_eq!(entry.stack[0].source().unwrap().id, class);
    assert!(tokens(&game, p, 5412).is_empty());
    finish_resolution(&mut game);
    let wolves = tokens(&game, p, 5412);
    assert_eq!(wolves.len(), 1);
    let wolf = game.object_view(wolves[0]);
    assert!(wolf.is_token() && wolf.has_subtype("Wolf"));
    assert_eq!((wolf.power, wolf.toughness, wolf.colors), (2, 2, 16));
    assert!(!wolf.tapped);

    let mut before_level = game.clone();
    attackers(&mut before_level, &[first, second]);
    assert!(before_level.observe(p).stack.is_empty());
    assert_eq!(before_level.counter_count(first, CounterKind::PlusOne), 0);

    pay_level(&mut game, class, 0, [0, 0, 0, 0, 1, 1]);
    finish_resolution(&mut game);
    assert_eq!(game.object_view(class).class_level, Some(2));
    let mut opposing_attack = game.clone();
    main_priority(&mut opposing_attack, p.other(), p.other());
    attackers(&mut opposing_attack, &[enemy]);
    assert!(opposing_attack.observe(p.other()).stack.is_empty());
    assert_eq!(
        opposing_attack.counter_count(enemy, CounterKind::PlusOne),
        0
    );

    attackers(&mut game, &[first, second]);
    let choices = reach(&mut game, |v| v.actions.contains(&target(first)));
    assert!(choices.actions.contains(&target(second)));
    for idle in [wolves[0], enemy] {
        reject(&mut game, target(idle));
    }
    take(&mut game, target(second));
    finish_targets(&mut game);
    let pending = game.observe(p);
    assert_eq!(pending.stack.len(), 1);
    assert_eq!(pending.stack[0].source().unwrap().id, class);
    finish_resolution(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(second, CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(second).power, 3);
}

#[test]
fn ranger_privately_shows_changing_tops_and_casts_only_creatures_at_normal_timing_and_cost() {
    let p = Player::P1;
    let mut game = scenario(p);
    let class = staged(&mut game, p, 8621, Zone::Hand);
    let island = put(&mut game, p, "Island", Zone::Battlefield);
    put(&mut game, p, "Forest", Zone::Battlefield);
    let draw = put(&mut game, p, "Think Twice", Zone::Hand);
    let land = put(&mut game, p, "Plains", Zone::Library);
    let instant = put(&mut game, p, "Shock", Zone::Library);
    let flash = put(&mut game, p, "Spectral Sailor", Zone::Library);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Library);
    cast(&mut game, class, None);
    finish_resolution(&mut game);
    for (ability, payment) in [(0, [0, 0, 0, 0, 1, 1]), (1, [0, 0, 0, 0, 1, 3])] {
        assert_eq!(known_top(&game, p, p), None);
        reject(&mut game, Action::AnnounceCast { card: creature });
        pay_level(&mut game, class, ability, payment);
        finish_resolution(&mut game);
    }
    assert_eq!(game.object_view(class).class_level, Some(3));
    assert_eq!(known_top(&game, p, p), Some(game.object_ref(creature)));
    assert_eq!(known_top(&game, p.other(), p), None);
    let mut off_turn = game.clone();
    main_priority(&mut off_turn, p.other(), p);
    assert_eq!(
        known_top(&off_turn, p, p),
        Some(off_turn.object_ref(creature))
    );
    reject(&mut off_turn, Action::AnnounceCast { card: creature });

    take(&mut game, Action::AnnounceCast { card: creature });
    assert_eq!(known_top(&game, p, p), None);
    take(
        &mut game,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 1, 1],
        },
    );
    let receipt = game.observe(p).stack.last().unwrap().cast.unwrap();
    assert_eq!(receipt.origin, Zone::Library);
    assert_eq!(receipt.payment, [0, 0, 0, 0, 1, 1]);
    finish_resolution(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(known_top(&game, p, p), Some(game.object_ref(flash)));

    let mut flash_turn = game.clone();
    main_priority(&mut flash_turn, p.other(), p);
    take(&mut flash_turn, Action::TapMana { card: island });
    take(&mut flash_turn, Action::AnnounceCast { card: flash });
    take(
        &mut flash_turn,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 0],
        },
    );
    assert_eq!(
        flash_turn
            .observe(p)
            .stack
            .last()
            .unwrap()
            .cast
            .unwrap()
            .origin,
        Zone::Library
    );
    finish_resolution(&mut flash_turn);
    assert_eq!(flash_turn.object_view(flash).zone, Zone::Battlefield);

    take(&mut game, Action::AnnounceCast { card: flash });
    take(
        &mut game,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 0],
        },
    );
    finish_resolution(&mut game);
    assert_eq!(known_top(&game, p, p), Some(game.object_ref(instant)));
    assert_eq!(known_top(&game, p.other(), p), None);
    reject(&mut game, Action::AnnounceCast { card: instant });
    cast(&mut game, draw, None);
    finish_resolution(&mut game);
    assert_eq!(game.object_view(instant).zone, Zone::Hand);
    assert_eq!(known_top(&game, p, p), Some(game.object_ref(land)));
    reject(&mut game, Action::PlayLand { card: land });
}

fn cast_think_twice(game: &mut Game, player: Player, card: CardId, generic: u32) {
    take(game, Action::AnnounceCast { card });
    let domain = game.observe(player).mana_payment.unwrap();
    assert_eq!(domain.required, [0, 1, 0, 0, 0, 0]);
    assert_eq!(domain.generic, generic);
    let payment = [0, 1 + generic, 0, 0, 0, 0];
    take(game, Action::PayCosts { payment });
    assert_eq!(
        game.observe(player)
            .stack
            .last()
            .unwrap()
            .cast
            .unwrap()
            .payment,
        payment
    );
    finish_resolution(game);
}

#[test]
fn monk_discounts_only_its_controllers_second_spell_on_each_players_turn() {
    let p = Player::P0;
    let mut game = scenario(p);
    staged(&mut game, p, 8647, Zone::Battlefield);
    let spells: Vec<_> = (0..6)
        .map(|_| put(&mut game, p, "Think Twice", Zone::Hand))
        .collect();
    let islands: Vec<_> = (0..5)
        .map(|_| put(&mut game, p, "Island", Zone::Battlefield))
        .collect();
    let opposing = [0, 1].map(|_| put(&mut game, p.other(), "Think Twice", Zone::Hand));
    for spell in opposing {
        if game.actor() != Some(p.other()) {
            take(&mut game, Action::Pass);
        }
        cast_think_twice(&mut game, p.other(), spell, 1);
    }
    for (turn, active) in [p, p.other()].into_iter().enumerate() {
        main_priority(&mut game, active, p);
        let view = game.observe(p);
        assert_eq!(view.players[p.index()].spells_cast_this_turn, 0);
        assert_eq!(
            view.players[p.other().index()].spells_cast_this_turn,
            if turn == 0 { 2 } else { 0 }
        );
        if turn == 1 {
            for &island in &islands {
                take(&mut game, Action::TapMana { card: island });
            }
        }
        for (index, generic) in [1, 0, 1].into_iter().enumerate() {
            if game.actor() != Some(p) {
                take(&mut game, Action::Pass);
            }
            cast_think_twice(&mut game, p, spells[turn * 3 + index], generic);
        }
        assert_eq!(game.observe(p).players[p.index()].spells_cast_this_turn, 3);
    }
}

#[test]
fn monk_level_two_bounces_an_optional_nonland_to_its_owner_and_rechecks_the_target() {
    let p = Player::P1;
    let mut game = scenario(p);
    let class = staged(&mut game, p, 8647, Zone::Hand);
    let land = put(
        &mut game,
        p.other(),
        "Scene of the Crime",
        Zone::Battlefield,
    );
    let stolen = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let steal = put(&mut game, p, "Confiscate", Zone::Hand);
    let blink = put(&mut game, p.other(), "Planar Incision", Zone::Hand);
    cast(&mut game, class, None);
    finish_resolution(&mut game);
    cast(&mut game, steal, Some(Target::Card(stolen)));
    finish_resolution(&mut game);
    assert_eq!(game.object_view(stolen).controller, p);
    pay_level(&mut game, class, 0, [1, 1, 0, 0, 0, 0]);
    assert_eq!(game.object_view(class).class_level, Some(1));
    pass_pair(&mut game);
    assert_eq!(game.object_view(class).class_level, Some(2));
    assert!(game.legal_actions().contains(&target(class)));
    reject(&mut game, target(land));
    let mut no_target = game.clone();
    take(&mut no_target, Action::FinishTargets);
    finish_resolution(&mut no_target);
    assert_eq!(no_target.object_view(stolen).controller, p);
    assert_eq!(no_target.object_view(steal).zone, Zone::Battlefield);

    let original = game.object_ref(stolen);
    take(&mut game, target(stolen));
    finish_targets(&mut game);
    let mut stale = game.clone();
    take(&mut stale, Action::Pass);
    cast(&mut stale, blink, Some(Target::Card(stolen)));
    finish_resolution(&mut stale);
    assert_ne!(stale.object_ref(stolen), original);
    assert_eq!(stale.object_view(stolen).zone, Zone::Battlefield);
    assert_eq!(stale.object_view(stolen).controller, p.other());

    finish_resolution(&mut game);
    let returned = game.object_view(stolen);
    assert_eq!((returned.zone, returned.owner), (Zone::Hand, p.other()));
    assert!(
        game.observe(p.other())
            .objects
            .iter()
            .any(|o| o.id == stolen && o.zone == Zone::Hand)
    );
    assert_eq!(game.object_view(steal).zone, Zone::Graveyard);
}

#[test]
fn monk_upkeep_grants_the_exact_exiled_spell_casting_rights_on_each_qualifying_turn() {
    let p = Player::P0;
    for (name, is_land) in [("Grizzly Bears", false), ("Forest", true)] {
        let mut game = scenario(p);
        let class = staged(&mut game, p, 8647, Zone::Hand);
        let first_spell = put(&mut game, p, "Shock", Zone::Hand);
        let later_spell = put(&mut game, p, "Shock", Zone::Hand);
        let land_in_hand = put(&mut game, p, "Plains", Zone::Hand);
        let top = put(&mut game, p, name, Zone::Library);
        let unrelated = put(&mut game, p, name, Zone::Exile);
        let mountain = put(&mut game, p, "Mountain", Zone::Battlefield);
        let forests = [0, 1].map(|_| put(&mut game, p, "Forest", Zone::Battlefield));
        let plains = [0, 1].map(|_| put(&mut game, p.other(), "Plains", Zone::Battlefield));
        let removal = put(&mut game, p.other(), "Disenchant", Zone::Hand);

        cast(&mut game, class, None);
        finish_resolution(&mut game);
        pay_level(&mut game, class, 0, [1, 1, 0, 0, 0, 0]);
        pass_pair(&mut game);
        take(&mut game, Action::FinishTargets);
        finish_resolution(&mut game);
        if !is_land {
            let mut lower = game.clone();
            main_priority(&mut lower, p.other(), p.other());
            let upkeep = reach(&mut lower, |v| v.step == Step::Upkeep && v.active == p);
            assert!(upkeep.stack.is_empty());
            assert_eq!(lower.object_view(top).zone, Zone::Library);
        }
        pay_level(&mut game, class, 1, [1, 1, 0, 0, 0, 1]);
        finish_resolution(&mut game);
        assert_eq!(game.object_view(class).class_level, Some(3));
        let theirs = reach(&mut game, |v| {
            v.step == Step::Upkeep && v.active == p.other()
        });
        assert!(theirs.stack.is_empty());
        assert_eq!(game.object_view(top).zone, Zone::Library);
        let ours = reach(&mut game, |v| {
            v.step == Step::Upkeep
                && v.active == p
                && v.decision == "priority"
                && v.stack
                    .iter()
                    .any(|packet| packet.source().is_some_and(|s| s.id == class))
        });
        assert_eq!(ours.stack.len(), 1);
        take(&mut game, Action::Pass);
        for land in plains {
            take(&mut game, Action::TapMana { card: land });
        }
        cast(&mut game, removal, Some(Target::Card(class)));
        finish_resolution(&mut game);
        assert_eq!(game.object_view(class).zone, Zone::Graveyard);
        let exiled = game.object_ref(top);
        for viewer in [p, p.other()] {
            assert!(
                game.observe(viewer)
                    .objects
                    .iter()
                    .any(|o| o.reference == exiled && o.zone == Zone::Exile)
            );
        }
        assert_eq!(
            game.observe(p).players[p.other().index()].spells_cast_this_turn,
            1
        );
        assert_eq!(game.observe(p).players[p.index()].spells_cast_this_turn, 0);
        let granted = Action::AnnounceExile { card: top };
        reject(&mut game, granted.clone());
        take(&mut game, Action::TapMana { card: mountain });
        cast(&mut game, first_spell, Some(Target::Player(p.other())));
        finish_resolution(&mut game);
        reject(&mut game, granted.clone());
        main_priority(&mut game, p, p);
        assert_eq!(game.observe(p).players[p.index()].spells_cast_this_turn, 1);
        assert!(
            game.legal_actions()
                .contains(&Action::PlayLand { card: land_in_hand })
        );
        if is_land {
            reject(&mut game, Action::PlayLand { card: top });
            reject(&mut game, granted);
            continue;
        }
        reject(&mut game, Action::AnnounceExile { card: unrelated });
        let mut now = game.clone();
        for land in forests {
            take(&mut now, Action::TapMana { card: land });
        }
        take(&mut now, granted.clone());
        let paid = [0, 0, 0, 0, 2, 0];
        take(&mut now, Action::PayCosts { payment: paid });
        let receipt = now.observe(p).stack.last().unwrap().cast.unwrap();
        assert_eq!((receipt.origin, receipt.payment), (Zone::Exile, paid));
        finish_resolution(&mut now);
        assert_eq!(now.object_view(top).zone, Zone::Battlefield);

        main_priority(&mut game, p.other(), p.other());
        main_priority(&mut game, p, p);
        assert_eq!(game.object_ref(top), exiled);
        reject(&mut game, granted.clone());
        take(&mut game, Action::TapMana { card: mountain });
        cast(&mut game, later_spell, Some(Target::Player(p.other())));
        finish_resolution(&mut game);
        assert!(game.observe(p).actions.contains(&granted));
        reject(&mut game, Action::AnnounceExile { card: unrelated });
    }
}
