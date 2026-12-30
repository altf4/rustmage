//! Named cards and live WAR rules interactions through the printed definitions.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn ready(game: &mut Game, action: &Action) {
    for _ in 0..24 {
        if game.legal_actions().contains(action) {
            return;
        }
        choose(game, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("did not reach {action:?} in {:?}", game.state.pending);
}

fn cast_card(game: &mut Game, player: Player, name: &str) -> CardId {
    let card = put(game, player, name, Zone::Hand);
    cast(game, card, None);
    card
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attack(game: &mut Game, cards: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in cards {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn hit(game: &mut Game, source: CardId, target: Target, combat: bool) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(source),
        target,
        amount: 1,
        combat,
        preventable: true,
    }]);
    if game.state.replacements.is_some() {
        assert!(!game.advance_replacements(false));
    }
}

fn walker(game: &mut Game, player: Player, name: &str, loyalty: u64) -> CardId {
    let id = put(game, player, name, Zone::Battlefield);
    game.add_counter(id, CounterKind::Loyalty, loyalty);
    id
}

#[test]
fn blackblade_animates_and_prevents_damage_on_own_turn_and_uses_both_loyalty_abilities() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = cast_card(&mut game, p, "Gideon Blackblade");
    settle(&mut game);
    let other = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 4);
    assert_eq!(game.object_view(source).kinds & 65, 65);
    assert_eq!(stats(&game, source), (4, 4));
    assert!(game.has_subtype(source, "Human") && game.has_subtype(source, "Soldier"));
    assert!(game.keywords(source).contains(Keywords::INDESTRUCTIBLE));
    hit(&mut game, enemy, Target::Card(source), true);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 4);
    assert_eq!(game.object_view(source).damage, 0);

    let mut ultimate = game.clone();
    ultimate.add_counter(source, CounterKind::Loyalty, 3);
    activate(&mut ultimate, source, 1);
    act(&mut ultimate, target(enemy));
    pay(&mut ultimate);
    settle(&mut ultimate);
    assert_eq!(ultimate.object_view(enemy).zone, Zone::Exile);

    activate(&mut game, source, 0);
    reject(&mut game, target(source));
    act(&mut game, target(other));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseKeyword { index: 1 });
    assert!(game.keywords(other).contains(Keywords::LIFELINK));
    game.state.active = p.other();
    assert_eq!(game.object_view(source).kinds & 65, 64);
    hit(&mut game, enemy, Target::Card(source), false);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 4);
}

#[test]
fn redirected_sweep_damage_exiles_a_planeswalker_only_if_it_names_permanents() {
    let p = Player::P0;
    let mut actual = Vec::new();
    let mut expected = Vec::new();
    for (name, destination) in [
        ("Yamabushi's Storm", Zone::Graveyard),
        ("Crush the Weak", Zone::Graveyard),
        ("Draconic Intervention", Zone::Graveyard),
        ("Underworld Fires", Zone::Exile),
    ] {
        let mut g = scenario(p);
        let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let recipient = walker(&mut g, p, "Liliana of the Veil", 1);
        cast_card(&mut g, p, "Gideon's Sacrifice");
        pass_pair(&mut g);
        let object = g.object_ref(recipient);
        act(&mut g, Action::ChooseEffectObject { object });
        settle(&mut g);

        if name == "Draconic Intervention" {
            let paid = put(&mut g, p, "Opt", Zone::Graveyard);
            let spell = put(&mut g, p, name, Zone::Hand);
            act(&mut g, Action::AnnounceCast { card: spell });
            let object = g.object_ref(paid);
            act(&mut g, Action::ChooseAdditionalCost { object });
            pay(&mut g);
        } else {
            cast_card(&mut g, p, name);
        }
        settle(&mut g);
        assert_eq!(g.object_view(ally).zone, Zone::Battlefield, "{name}");
        assert_eq!(g.object_view(ally).damage, 0, "{name}");
        actual.push((name, g.object_view(recipient).zone));
        expected.push((name, destination));
    }
    assert_eq!(actual, expected);
}

#[test]
fn gideons_sacrifice_redirects_player_and_permanent_damage_without_targeting() {
    let p = Player::P0;
    let mut game = scenario(p);
    let recipient = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let ally = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, p, "Forest", Zone::Battlefield);
    cast_card(&mut game, p, "Gideon's Sacrifice");
    pass_pair(&mut game);
    let invalid = game.object_ref(land);
    reject(&mut game, Action::ChooseEffectObject { object: invalid });
    let object = game.object_ref(recipient);
    act(&mut game, Action::ChooseEffectObject { object });
    hit(&mut game, enemy, Target::Player(p), false);
    hit(&mut game, enemy, Target::Card(ally), true);
    assert_eq!(game.state.players[p.index()].life, 20);
    assert_eq!(game.object_view(ally).damage, 0);
    assert_eq!(game.object_view(recipient).damage, 2);
    game.move_object(recipient, Zone::Graveyard);
    hit(&mut game, enemy, Target::Player(p), false);
    assert_eq!(game.state.players[p.index()].life, 19);
}

#[test]
fn triumph_sacrifices_two_declared_combatants_with_gideon() {
    let p = Player::P0;
    let mut initial = scenario(p.other());
    let gideon = walker(&mut initial, p, "Gideon Blackblade", 4);
    let first = put(&mut initial, p.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut initial, p.other(), "Hill Giant", Zone::Battlefield);
    let idle = put(&mut initial, p.other(), "Grizzly Bears", Zone::Battlefield);
    attack(&mut initial, &[first, second]);
    act(&mut initial, Action::Pass);
    for count in [1, 2] {
        let mut game = initial.clone();
        if count == 1 {
            game.move_object(gideon, Zone::Graveyard);
        }
        let spell = put(&mut game, p, "Gideon's Triumph", Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(p.other())));
        pass_pair(&mut game);
        let object = game.object_ref(idle);
        reject(&mut game, Action::Sacrifice { object });
        for card in [first, second].into_iter().take(count) {
            let object = game.object_ref(card);
            act(&mut game, Action::Sacrifice { object });
        }
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        assert_eq!(
            game.object_view(second).zone,
            if count == 2 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn oathsworn_animates_leads_the_declared_cohort_and_exiles_its_enemies() {
    let p = Player::P0;
    let mut game = scenario(p);
    let gideon = walker(&mut game, p, "Gideon, the Oathsworn", 4);
    let first = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let enemy_land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    let mut ultimate = game.clone();
    ultimate.add_counter(gideon, CounterKind::Loyalty, 6);
    activate(&mut ultimate, gideon, 1);
    pay(&mut ultimate);
    settle(&mut ultimate);
    assert_eq!(ultimate.object_view(gideon).zone, Zone::Exile);
    assert_eq!(ultimate.object_view(enemy).zone, Zone::Exile);
    assert!(ultimate.on_battlefield(first));
    assert!(ultimate.on_battlefield(enemy_land));

    activate(&mut game, gideon, 0);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, gideon), (5, 5));
    assert_eq!(game.object_view(gideon).kinds & 65, 65);
    assert_eq!(game.object_view(gideon).colors, 1);
    assert!(game.has_subtype(gideon, "Soldier"));
    hit(&mut game, enemy, Target::Card(gideon), false);
    assert_eq!(game.counter_count(gideon, CounterKind::Loyalty), 6);

    attack(&mut game, &[first, second, gideon]);
    settle(&mut game);
    for card in [first, second] {
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), 1);
    }
    assert_eq!(game.counter_count(gideon, CounterKind::PlusOne), 0);
}

#[test]
fn battle_cry_and_ruse_recover_only_their_named_walkers_after_their_first_effect() {
    let p = Player::P0;
    for ruse in [false, true] {
        let mut game = scenario(p);
        let name = if ruse {
            "Jace, Arcane Strategist"
        } else {
            "Gideon, the Oathsworn"
        };
        let spell_name = if ruse {
            "Jace's Ruse"
        } else {
            "Gideon's Battle Cry"
        };
        let valid = put(&mut game, p, name, Zone::Graveyard);
        let invalid = put(&mut game, p, "Gideon Blackblade", Zone::Graveyard);
        let friend = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
        let spell = put(&mut game, p, spell_name, Zone::Hand);
        if ruse {
            announce(
                &mut game,
                spell,
                &[Target::Card(friend), Target::Card(enemy)],
            );
        } else {
            cast(&mut game, spell, None);
        }
        pass_pair(&mut game);
        if ruse {
            assert_eq!(game.object_view(friend).zone, Zone::Hand);
            assert_eq!(game.object_view(enemy).zone, Zone::Hand);
        } else {
            assert_eq!(game.counter_count(friend, CounterKind::PlusOne), 1);
            assert_eq!(game.counter_count(enemy, CounterKind::PlusOne), 0);
        }
        let rng = game.state.rng.0;
        act(&mut game, Action::ChooseOptional { accept: true });
        act(
            &mut game,
            Action::ChooseSearchZones {
                library: false,
                graveyard: true,
            },
        );
        reject(&mut game, Action::ChooseSearch { card: invalid });
        act(&mut game, Action::ChooseSearch { card: valid });
        act(&mut game, Action::FinishSearch);
        assert_eq!(game.object_view(valid).zone, Zone::Hand);
        assert_eq!(game.state.rng.0, rng);
    }
}

#[test]
fn matching_walkers_unlock_company_projection_and_jaces_triumph() {
    let p = Player::P0;
    let mut game = scenario(p);
    let company = put(&mut game, p, "Gideon's Company", Zone::Battlefield);
    let projection = put(&mut game, p, "Jace's Projection", Zone::Battlefield);
    let friendly = walker(&mut game, p, "Jace, Wielder of Mysteries", 4);
    let enemy = walker(&mut game, p.other(), "Gideon Blackblade", 4);
    let giant = cast_card(&mut game, p, "Bulwark Giant");
    settle(&mut game);
    assert_eq!(stats(&game, giant), (3, 6));
    assert_eq!(game.counter_count(company, CounterKind::PlusOne), 2);
    for (source, eligible, ineligible) in
        [(company, enemy, friendly), (projection, friendly, enemy)]
    {
        activate(&mut game, source, 0);
        reject(&mut game, target(ineligible));
        act(&mut game, target(eligible));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.counter_count(eligible, CounterKind::Loyalty), 5);
    }

    for draws in [2, 3] {
        let mut branch = game.clone();
        if draws == 2 {
            branch.move_object(friendly, Zone::Graveyard);
        }
        cast_card(&mut branch, p, "Jace's Triumph");
        for _ in 0..24 {
            if branch.state.stack.is_empty() && branch.state.pending == Pending::Priority {
                break;
            }
            choose(&mut branch, |action| {
                matches!(action, Action::Pass | Action::PutTrigger { .. })
            });
        }
        assert_eq!(branch.state.players[p.index()].cards_drawn_this_turn, draws);
        assert_eq!(
            branch.counter_count(projection, CounterKind::PlusOne),
            draws
        );
    }
}

#[test]
fn oketra_makes_a_vigilant_zombie_and_optionally_returns_third() {
    let p = Player::P0;
    let mut game = scenario(p);
    let god = put(&mut game, p, "God-Eternal Oketra", Zone::Battlefield);
    assert!(game.keywords(god).contains(Keywords::DOUBLE_STRIKE));
    let bear = cast_card(&mut game, p, "Bear Cub");
    pass_pair(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Stack);
    let tokens: Vec<_> = game
        .observe(p)
        .objects
        .into_iter()
        .filter(|o| o.zone == Zone::Battlefield && o.is_token())
        .collect();
    let [token] = tokens.as_slice() else {
        panic!("expected one Zombie Warrior");
    };
    assert!(token.has_subtype("Zombie") && token.has_subtype("Warrior"));
    assert_eq!(stats(&game, token.id), (4, 4));
    assert!(game.keywords(token.id).contains(Keywords::VIGILANCE));
    settle(&mut game);
    let murder = put(&mut game, p, "Murder", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(god)));
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(god).zone, Zone::Graveyard);
    act(&mut game, Action::ChooseOptional { accept: true });
    let library = &game.state.players[p.index()].library;
    assert_eq!(library[library.len() - 3], god);
}

#[test]
fn kefnet_keeps_the_draw_private_until_revealed_and_casts_for_two_less() {
    let p = Player::P0;
    let mut game = scenario(p.other());
    let god = put(&mut game, p, "God-Eternal Kefnet", Zone::Battlefield);
    assert!(game.keywords(god).contains(Keywords::FLYING));
    let original = put(&mut game, p, "Divination", Zone::Library);
    act(&mut game, Action::Pass);
    cast_card(&mut game, p, "Quick Study");
    pass_pair(&mut game);
    assert_eq!(
        game.observe(p).first_draw_reveal.unwrap().object.card,
        original
    );
    assert!(game.observe(p.other()).first_draw_reveal.is_none());
    act(&mut game, Action::RevealDrawnCard);
    game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    pass_pair(&mut game);
    let offer = game.observe(p).resolution_free_casts.unwrap();
    assert_eq!(offer.paid.unwrap().generic_reduction, 2);
    let copy = offer.remaining[0];
    act(
        &mut game,
        Action::CastRevealedDuringResolution {
            object: copy,
            face: CastFace::Normal,
        },
    );
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 0],
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 4);
    assert_eq!(game.object_view(original).zone, Zone::Hand);
    game.move_object(god, Zone::Exile);
    game.prepare_triggers();
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    let library = &game.state.players[p.index()].library;
    assert_eq!(library[library.len() - 3], god);
}

#[test]
fn wanderer_prevents_only_other_noncombat_damage_and_exiles_at_four_power() {
    let p = Player::P0;
    let mut game = scenario(p);
    let wanderer = walker(&mut game, p, "The Wanderer", 5);
    let ally = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Shivan Dragon", Zone::Battlefield);
    hit(&mut game, enemy, Target::Card(ally), false);
    hit(&mut game, enemy, Target::Player(p), false);
    hit(&mut game, enemy, Target::Card(wanderer), false);
    assert_eq!(game.object_view(ally).damage, 0);
    assert_eq!(game.state.players[p.index()].life, 20);
    assert_eq!(game.counter_count(wanderer, CounterKind::Loyalty), 4);
    hit(&mut game, enemy, Target::Card(ally), true);
    assert_eq!(game.object_view(ally).damage, 1);

    activate(&mut game, wanderer, 0);
    reject(&mut game, target(ally));
    act(&mut game, target(enemy));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Exile);
}

#[test]
fn parhelion_crews_at_four_and_two_flying_angels_choose_defenders() {
    let p = Player::P0;
    let mut game = scenario(p);
    let flagship = put(&mut game, p, "Parhelion II", Zone::Battlefield);
    let first = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = walker(&mut game, p.other(), "Ajani, Strength of the Pride", 4);
    activate(&mut game, flagship, 0);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let object = game.object_ref(first);
    act(&mut game, Action::ChooseCrewer { object });
    reject(&mut game, Action::FinishCrew);
    let object = game.object_ref(second);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert!(game.is_creature(flagship));
    assert_eq!(stats(&game, flagship), (5, 5));
    assert!(game.keywords(flagship).contains(Keywords::FIRST_STRIKE));

    attack(&mut game, &[flagship]);
    pass_pair(&mut game);
    for defender in [
        CombatDefender::Planeswalker(game.object_ref(enemy)),
        CombatDefender::Player(p.other()),
    ] {
        act(&mut game, Action::ChooseMobilizeDefender { defender });
    }
    assert!(!game.object_view(flagship).tapped);
    let angels: Vec<_> = game
        .state
        .attackers
        .iter()
        .filter(|row| row.card != flagship)
        .collect();
    assert_eq!(angels.len(), 2);
    assert_ne!(angels[0].defender, angels[1].defender);
    for angel in angels {
        assert_eq!(stats(&game, angel.card), (4, 4));
        assert!(!game.object_view(angel.card).tapped);
        assert!(
            game.keywords(angel.card)
                .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
        );
    }
}

#[test]
fn single_combat_keeps_one_per_player_and_prohibits_new_creatures_and_planeswalkers() {
    let p = Player::P0;
    let mut game = scenario(p);
    let first = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let own = walker(&mut game, p, "The Wanderer", 5);
    let enemy = walker(&mut game, p.other(), "Gideon Blackblade", 4);
    cast_card(&mut game, p, "Single Combat");
    pass_pair(&mut game);
    for id in [own, second] {
        let object = game.object_ref(id);
        act(&mut game, Action::ChooseEffectObject { object });
    }
    for id in [first, enemy] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    for id in [own, second] {
        assert!(game.on_battlefield(id));
    }
    for name in ["Bear Cub", "The Wanderer"] {
        let card = put(&mut game, p, name, Zone::Hand);
        reject(&mut game, Action::AnnounceCast { card });
    }
    let card = put(&mut game, p, "Divination", Zone::Hand);
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card })
    );
}

#[test]
fn tomik_prohibits_enemy_land_targets_and_graveyard_land_plays() {
    let p = Player::P0;
    let mut game = scenario(p);
    let tomik = put(
        &mut game,
        p.other(),
        "Tomik, Distinguished Advokist",
        Zone::Battlefield,
    );
    assert!(game.keywords(tomik).contains(Keywords::FLYING));
    put(&mut game, p, "Conduit of Worlds", Zone::Battlefield);
    let land = put(&mut game, p, "Forest", Zone::Graveyard);
    put(&mut game, p.other(), "Island", Zone::Battlefield);
    let wildfire = put(&mut game, p, "Cleansing Wildfire", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: wildfire });
    reject(&mut game, Action::PlayLand { card: land });
    game.move_object(tomik, Zone::Graveyard);
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: wildfire })
    );
    assert!(
        game.legal_actions()
            .contains(&Action::PlayLand { card: land })
    );
}

#[test]
fn fblthp_draws_two_from_its_library_and_shuffles_when_targeted_by_a_spell() {
    let p = Player::P0;
    let mut game = scenario(p);
    let fblthp = put(&mut game, p, "Fblthp, the Lost", Zone::Library);
    put(&mut game, p, "Augur of Autumn", Zone::Battlefield);
    put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
    put(&mut game, p, "Hill Giant", Zone::Battlefield);
    cast(&mut game, fblthp, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(fblthp)));
    settle(&mut game);
    assert_eq!(game.object_view(fblthp).zone, Zone::Library);
    assert!(game.state.players[p.index()].library.contains(&fblthp));
}

#[test]
fn arcane_strategist_rewards_the_second_draw_and_enables_unblocked_attacks() {
    let p = Player::P0;
    let mut game = scenario(p);
    let jace = walker(&mut game, p, "Jace, Arcane Strategist", 4);
    let friend = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let mut ultimate = game.clone();
    ultimate.add_counter(jace, CounterKind::Loyalty, 4);
    activate(&mut ultimate, jace, 1);
    pay(&mut ultimate);
    settle(&mut ultimate);
    // CR 611.2c. As with Tezzeret's Gatebreaker, this modifies blocking rules
    // for your creatures, including later entrants and changes of control.
    let late = put(&mut ultimate, p, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut ultimate, p.other(), "Hill Giant", Zone::Battlefield);
    assert!(!ultimate.can_block_pair(blocker, friend));
    assert!(!ultimate.can_block_pair(blocker, late));
    assert!(!ultimate.keywords(enemy).contains(Keywords::CANT_BE_BLOCKED));
    for viewer in [p, p.other()] {
        assert_eq!(
            ultimate.observe(viewer).controlled_creatures_unblockable,
            Some([true, false])
        );
    }
    ultimate.change_controller(ultimate.object_ref(enemy), p);
    assert!(!ultimate.can_block_pair(blocker, enemy));
    ultimate.finish_cleanup();
    assert_eq!(ultimate.observe(p).controlled_creatures_unblockable, None);
    ultimate.finish_cleanup();
    for recipient in [friend, late, enemy] {
        assert!(ultimate.can_block_pair(blocker, recipient));
    }

    activate(&mut game, jace, 0);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.counter_count(jace, CounterKind::Loyalty), 5);
    cast_card(&mut game, p, "Divination");
    ready(&mut game, &target(friend));
    reject(&mut game, target(enemy));
    act(&mut game, target(friend));
    settle(&mut game);
    assert_eq!(game.counter_count(friend, CounterKind::PlusOne), 1);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 3);
}

#[test]
fn wielder_mills_then_draws_and_wins_when_a_draw_reaches_an_empty_library() {
    let p = Player::P0;
    let mut game = scenario(p);
    let jace = walker(&mut game, p, "Jace, Wielder of Mysteries", 4);
    let mut ultimate = game.clone();
    let remove = ultimate.state.players[p.index()].library[0];
    ultimate.move_object(remove, Zone::Exile);
    ultimate.add_counter(jace, CounterKind::Loyalty, 5);
    activate(&mut ultimate, jace, 1);
    pay(&mut ultimate);
    settle(&mut ultimate);
    assert_eq!(ultimate.state.players[p.index()].cards_drawn_this_turn, 7);
    assert_eq!(ultimate.outcome(), Some(Outcome::Winner(p)));

    activate(&mut game, jace, 0);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].library.len(), 6);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    for card in game.state.players[p.index()].library.clone() {
        game.move_object(card, Zone::Exile);
    }
    cast_card(&mut game, p, "Divination");
    settle(&mut game);
    assert_eq!(game.outcome(), Some(Outcome::Winner(p)));
}

#[test]
fn kasmina_creates_a_wizard_loots_and_taxes_an_opponents_target_bundle() {
    let p = Player::P0;
    let mut game = scenario(p);
    let kasmina = walker(&mut game, p, "Kasmina, Enigmatic Mentor", 5);
    let discard = put(&mut game, p, "Forest", Zone::Library);
    activate(&mut game, kasmina, 0);
    pay(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: discard });
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    let wizard = game
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.zone == Zone::Battlefield && o.is_token() && o.has_subtype("Wizard"))
        .unwrap();
    assert_eq!(stats(&game, wizard.id), (2, 2));
    assert_eq!(wizard.colors, 2);

    act(&mut game, Action::Pass);
    let shock = put(&mut game, p.other(), "Shock", Zone::Hand);
    game.state.players[p.other().index()].mana = [0, 0, 0, 3, 0, 0];
    act(&mut game, Action::AnnounceCast { card: shock });
    act(&mut game, target(wizard.id));
    reject(
        &mut game,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 0, 0, 3, 0, 0],
        },
    );
    settle(&mut game);
    assert!(!game.on_battlefield(wizard.id));
}

#[test]
fn narset_limits_only_opposing_draws_and_reveals_a_noncreature_nonland() {
    let p = Player::P0;
    let mut game = scenario(p);
    let narset = walker(&mut game, p, "Narset, Parter of Veils", 5);
    let land = put(&mut game, p, "Island", Zone::Library);
    let creature = put(&mut game, p, "Bear Cub", Zone::Library);
    let instant = put(&mut game, p, "Shock", Zone::Library);
    activate(&mut game, narset, 0);
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(p).library_selection.unwrap().remaining.len(),
        4
    );
    for card in [land, creature] {
        reject(&mut game, Action::SelectLibrary { card });
    }
    act(&mut game, Action::SelectLibrary { card: instant });
    act(&mut game, Action::FinishLibrarySelection);
    assert!(
        game.observe(p.other())
            .known_hand
            .contains(&game.object_ref(instant))
    );
    cast_card(&mut game, p, "Divination");
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
    act(&mut game, Action::Pass);
    cast_card(&mut game, p.other(), "Quick Study");
    settle(&mut game);
    assert_eq!(
        game.state.players[p.other().index()].cards_drawn_this_turn,
        1
    );
}

#[test]
fn reversal_retargets_the_copy_and_returns_the_original_to_its_owner() {
    let p = Player::P0;
    let mut game = scenario(p.other());
    let resident = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let shock = put(&mut game, p.other(), "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(resident)));
    act(&mut game, Action::Pass);
    let reversal = put(&mut game, p, "Narset's Reversal", Zone::Hand);
    cast(&mut game, reversal, Some(Target::Spell(shock)));
    pass_pair(&mut game);
    assert!(game.observe(p).retarget.is_some());
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(p.other()),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.object_view(shock).zone, Zone::Hand);
    assert!(game.on_battlefield(resident));
    assert_eq!(game.state.players[p.other().index()].life, 18);
}

#[test]
fn sphinx_returns_an_owned_or_borrowed_nonland_before_its_countered_entry() {
    let p = Player::P0;
    let mut game = scenario(p);
    let borrowed = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let object = game.object_ref(borrowed);
    game.record_control(object, p, None);
    let land = put(&mut game, p, "Forest", Zone::Battlefield);
    let sphinx = cast_card(&mut game, p, "Rescuer Sphinx");
    pass_pair(&mut game);
    let land_ref = game.object_ref(land);
    reject(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Object(land_ref),
        },
    );
    let mut declined = game.clone();
    act(
        &mut declined,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Declined,
        },
    );
    assert_eq!(stats(&declined, sphinx), (3, 2));
    assert!(declined.on_battlefield(borrowed));
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Object(object),
        },
    );
    assert_eq!(game.object_view(borrowed).zone, Zone::Hand);
    assert_eq!(game.object_view(borrowed).owner, p.other());
    assert_eq!(stats(&game, sphinx), (4, 3));
    assert!(game.keywords(sphinx).contains(Keywords::FLYING));
}

#[test]
fn spark_double_copies_both_live_gideon_types_and_enters_with_both_counters() {
    let p = Player::P0;
    let mut game = scenario(p);
    let gideon = walker(&mut game, p, "Gideon Blackblade", 6);
    game.add_counter(gideon, CounterKind::PlusOne, 2);
    let foe = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let spark = cast_card(&mut game, p, "Spark Double");
    pass_pair(&mut game);
    let foe_ref = game.object_ref(foe);
    reject(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(foe_ref),
        },
    );
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseEntryCopy { object: None });
    assert_eq!(decline.object_view(spark).zone, Zone::Graveyard);
    let model = game.object_ref(gideon);
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(model),
        },
    );
    assert_eq!(game.object_view(spark).kinds & 65, 65);
    assert!(!game.object_view(spark).is_legendary());
    assert_eq!(game.counter_count(spark, CounterKind::Loyalty), 5);
    assert_eq!(game.counter_count(spark, CounterKind::PlusOne), 1);
    assert_eq!(stats(&game, spark), (5, 5));
}

#[test]
fn time_twist_returns_the_exact_card_at_end_step_under_its_owner() {
    let p = Player::P0;
    let mut game = scenario(p);
    let borrowed = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let object = game.object_ref(borrowed);
    game.record_control(object, p, None);
    let twist = put(&mut game, p, "Teferi's Time Twist", Zone::Hand);
    cast(&mut game, twist, Some(Target::Card(borrowed)));
    settle(&mut game);
    assert_eq!(game.object_view(borrowed).zone, Zone::Exile);
    game.state.step = Step::Main2;
    game.give_priority();
    pass_pair(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(borrowed));
    assert_eq!(game.object_view(borrowed).controller, p.other());
    assert_eq!(game.counter_count(borrowed, CounterKind::PlusOne), 1);
}
