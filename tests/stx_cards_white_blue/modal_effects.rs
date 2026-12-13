use super::*;

fn mode(game: &mut Game, card: CardId, mode: u16) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseMode { mode });
}

#[test]
fn beaming_defiance_validates_ownership_and_hexproof_stops_a_pending_opposing_destroy() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let guardian = put(&mut game, p, "Ageless Guardian", Zone::Hand);
    let enemy = put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
    let destroy = put(&mut game, q, "Murder", Zone::Hand);
    let protection = put(&mut game, p, "Beaming Defiance", Zone::Hand);
    cast(&mut game, guardian, None);
    settle(&mut game);
    let original = visible(&game, p, guardian);
    assert_eq!(
        (original.power, original.toughness, original.keywords),
        (1, 4, Keywords::NONE)
    );
    assert!(original.has_subtype("Spirit") && original.has_subtype("Soldier"));
    act(&mut game, Action::Pass);
    cast(&mut game, destroy, Some(Target::Card(guardian)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: protection });
    reject(&mut game, target(enemy));
    act(&mut game, target(guardian));
    finish_targets(&mut game);
    settle(&mut game);
    let protected = visible(&game, q, guardian);
    assert_eq!(
        (protected.zone, protected.power, protected.toughness),
        (Zone::Battlefield, 3, 6)
    );
    assert!(protected.keywords.contains(Keywords::HEXPROOF));
    next_main(&mut game, q);
    let expired = visible(&game, q, guardian);
    assert_eq!((expired.power, expired.toughness), (1, 4));
    assert!(!expired.keywords.contains(Keywords::HEXPROOF));
}

#[test]
fn defend_the_campus_pumps_its_team_or_rechecks_the_opposing_targets_power() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let own = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let small = put(&mut root, q, "Hill Giant", Zone::Battlefield);
    let large = put(&mut root, q, "Shivan Dragon", Zone::Battlefield);
    let spell = put(&mut root, p, "Defend the Campus", Zone::Hand);
    let shrink = put(&mut root, p, "Shocking Grasp", Zone::Hand);
    let mut pump = root.clone();
    mode(&mut pump, spell, 0);
    finish_if_asked(&mut pump);
    settle(&mut pump);
    assert_eq!(
        (
            visible(&pump, p, own).power,
            visible(&pump, p, own).toughness
        ),
        (3, 3)
    );
    assert_eq!(visible(&pump, p, small).power, 3);
    mode(&mut root, spell, 1);
    reject(&mut root, target(small));
    act(&mut root, target(large));
    finish_targets(&mut root);
    let mut unchanged = root.clone();
    settle(&mut unchanged);
    assert_eq!(visible(&unchanged, p, large).zone, Zone::Graveyard);
    cast(&mut root, shrink, Some(Target::Card(large)));
    settle(&mut root);
    assert_eq!(
        (
            visible(&root, p, large).zone,
            visible(&root, p, large).power
        ),
        (Zone::Battlefield, 3)
    );
}

#[test]
fn professors_warning_modes_separate_a_death_counter_from_protection_and_lash_bypasses_indestructible()
 {
    let p = Player::P1;
    for index in [0, 1] {
        let mut game = scenario(p);
        let candidate = put(&mut game, p, "Promising Duskmage", Zone::Battlefield);
        let other = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let murder = put(&mut game, p, "Murder", Zone::Hand);
        let warning = put(&mut game, p, "Professor's Warning", Zone::Hand);
        let mut zero = game.clone();
        cast(&mut zero, murder, Some(Target::Card(candidate)));
        settle(&mut zero);
        assert_eq!(zero.observe(p).players[p.index()].cards_drawn_this_turn, 0);
        cast(&mut game, murder, Some(Target::Card(candidate)));
        mode(&mut game, warning, index);
        act(&mut game, target(candidate));
        finish_targets(&mut game);
        passes(&mut game);
        let defended = visible(&game, p, candidate);
        assert_eq!(
            defended.keywords.contains(Keywords::INDESTRUCTIBLE),
            index == 1
        );
        assert_eq!(
            defended.counters.get(CounterKind::PlusOne),
            u64::from(index == 0)
        );
        settle(&mut game);
        if index == 0 {
            assert_eq!(visible(&game, p, candidate).zone, Zone::Graveyard);
            assert_eq!(game.observe(p).players[p.index()].cards_drawn_this_turn, 1);
        } else {
            assert_eq!(visible(&game, p, candidate).zone, Zone::Battlefield);
            assert_eq!(game.observe(p).players[p.index()].cards_drawn_this_turn, 0);
            let lash = put(&mut game, p, "Lash of Malice", Zone::Hand);
            let mut survival = game.clone();
            cast(&mut survival, lash, Some(Target::Card(candidate)));
            settle(&mut survival);
            assert_eq!(
                (
                    visible(&survival, p, candidate).power,
                    visible(&survival, p, candidate).toughness
                ),
                (4, 1)
            );
            next_main(&mut survival, p.other());
            let expired = visible(&survival, p, candidate);
            assert_eq!((expired.power, expired.toughness), (2, 3));
            assert!(!expired.keywords.contains(Keywords::INDESTRUCTIBLE));
            let protect = put(&mut game, p, "Professor's Warning", Zone::Hand);
            mode(&mut game, protect, 1);
            act(&mut game, target(other));
            finish_targets(&mut game);
            settle(&mut game);
            cast(&mut game, lash, Some(Target::Card(other)));
            settle(&mut game);
            assert_eq!(visible(&game, p, other).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn callous_bloodmage_chooses_its_entry_mode_and_compensation_belongs_to_the_correct_player() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let own = put(&mut root, p, "Island", Zone::Graveyard);
    let dead = put(&mut root, q, "Hill Giant", Zone::Graveyard);
    let source = put(&mut root, p, "Callous Bloodmage", Zone::Hand);
    cast(&mut root, source, None);
    passes(&mut root);
    for index in 0..3 {
        let mut game = root.clone();
        act(&mut game, Action::ChooseMode { mode: index });
        if index == 2 {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(q),
                },
            );
            finish_if_asked(&mut game);
        }
        settle(&mut game);
        let view = game.observe(p);
        assert_eq!(
            view.players[p.index()].cards_drawn_this_turn,
            u64::from(index == 1)
        );
        assert_eq!(
            view.players[p.index()].life,
            if index == 1 { 19 } else { 20 }
        );
        let pests: Vec<_> = view.objects.iter().filter(|o| o.is_token()).collect();
        assert_eq!(pests.len(), usize::from(index == 0));
        if index == 0 {
            assert_eq!(
                (pests[0].card, pests[0].controller),
                (Card::from_catalogue_id(8985), p)
            );
        }
        assert_eq!(
            visible(&game, p, dead).zone,
            if index == 2 {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(visible(&game, p, own).zone, Zone::Graveyard);
    }
}

#[test]
fn umbral_juke_targets_the_sacrificing_player_or_creates_an_independent_flying_inkling() {
    let p = Player::P1;
    let q = p.other();
    let mut root = scenario(p);
    let spell = put(&mut root, p, "Umbral Juke", Zone::Hand);
    let old = put(&mut root, q, "Grizzly Bears", Zone::Battlefield);
    let kept = put(&mut root, q, "Hill Giant", Zone::Battlefield);
    let artifact = put(&mut root, q, "Mox Jasper", Zone::Battlefield);
    let mut token = root.clone();
    mode(&mut token, spell, 1);
    finish_if_asked(&mut token);
    settle(&mut token);
    let observed = token.observe(q);
    let inkling = observed.objects.iter().find(|o| o.is_token()).unwrap();
    assert_eq!(
        (
            inkling.card,
            inkling.controller,
            inkling.colors,
            inkling.power,
            inkling.toughness
        ),
        (Card::from_catalogue_id(8984), p, 5, 2, 1)
    );
    assert!(inkling.keywords.contains(Keywords::FLYING));
    mode(&mut root, spell, 0);
    act(
        &mut root,
        Action::ChooseTarget {
            target: Target::Player(q),
        },
    );
    finish_targets(&mut root);
    passes(&mut root);
    assert_eq!(root.actor(), Some(q));
    let ineligible = visible(&root, q, artifact).reference;
    reject(&mut root, Action::Sacrifice { object: ineligible });
    let chosen = visible(&root, q, old).reference;
    act(&mut root, Action::Sacrifice { object: chosen });
    settle(&mut root);
    assert_eq!(visible(&root, p, old).zone, Zone::Graveyard);
    assert_eq!(visible(&root, p, kept).zone, Zone::Battlefield);
}

#[test]
fn tempted_by_the_oriq_offers_zero_or_one_eligible_opposing_creature_or_planeswalker() {
    let q = Player::P0;
    let p = q.other();
    let mut root = scenario(q);
    let own = put(&mut root, p, "High Fae Trickster", Zone::Battlefield);
    let expensive = put(&mut root, q, "Hill Giant", Zone::Battlefield);
    let cheap = put(&mut root, q, "Grizzly Bears", Zone::Battlefield);
    let walker = put(&mut root, q, "Liliana of the Veil", Zone::Hand);
    let spell = put(&mut root, p, "Tempted by the Oriq", Zone::Hand);
    cast(&mut root, walker, None);
    settle(&mut root);
    act(&mut root, Action::Pass);
    act(&mut root, Action::AnnounceCast { card: spell });
    reject(&mut root, target(own));
    reject(&mut root, target(expensive));
    for selected in [None, Some(walker), Some(cheap)] {
        let mut game = root.clone();
        if let Some(id) = selected {
            act(&mut game, target(id));
        }
        finish_targets(&mut game);
        settle(&mut game);
        for id in [cheap, walker] {
            let found = visible(&game, q, id);
            assert_eq!(found.owner, q);
            assert_eq!(found.controller, if selected == Some(id) { p } else { q });
        }
    }
}
