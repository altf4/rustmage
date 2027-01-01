//! Creature grants, attacking requirements and characteristics that follow control.
use crate::{
    flows::{advance, announce_activation, resolve},
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn raider_is_required_only_when_able_and_warcaller_enables_both_fresh_minotaurs() {
    let mut g = scenario(P);
    let raider = put(&mut g, P, "Deathbellow Raider", Hand);
    cast(&mut g, raider, None);
    settle(&mut g);
    assert_eq!(stats(&g, raider), (2, 3));
    let mut sick = g.clone();
    advance(&mut sick, |s| s.state.pending == Pending::Attackers);
    reject(&mut sick, Action::Attack { card: raider });
    act(&mut sick, Action::FinishAttackers);

    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let enemy = put(&mut g, Q, "Deathbellow Raider", Battlefield);
    let caller = put(&mut g, P, "Kragma Warcaller", Hand);
    cast(&mut g, caller, None);
    settle(&mut g);
    for id in [raider, caller] {
        assert!(g.keywords(id).contains(Keywords::HASTE));
    }
    for id in [bear, enemy] {
        assert!(!g.keywords(id).contains(Keywords::HASTE));
    }
    advance(&mut g, |s| s.state.pending == Pending::Attackers);
    act(&mut g, Action::Attack { card: caller });
    act(&mut g, Action::Attack { card: bear });
    reject(&mut g, Action::FinishAttackers);
    branch(&mut g, Action::Attack { card: raider });
    act(&mut g, Action::FinishAttackers);
    resolve(&mut g);
    assert_eq!(stats(&g, caller), (4, 3));
    assert_eq!(stats(&g, raider), (4, 3));
    assert_eq!(stats(&g, bear), (2, 2));
    assert_eq!(stats(&g, enemy), (2, 3));
    g.move_object(caller, Exile);
    assert!(!g.keywords(raider).contains(Keywords::HASTE));
    assert_eq!(stats(&g, raider), (4, 3));
    advance(&mut g, |s| s.state.step == Step::End);
    passes(&mut g);
    assert_eq!(stats(&g, raider), (2, 3));
}

#[test]
fn rageblood_shamans_count_other_minotaurs_per_controller_including_changelings() {
    let mut g = scenario(P);
    let first = put(&mut g, P, "Rageblood Shaman", Battlefield);
    let raider = put(&mut g, P, "Deathbellow Raider", Battlefield);
    let changeling = put(&mut g, P, "Universal Automaton", Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let enemy = put(&mut g, Q, "Deathbellow Raider", Battlefield);
    assert_eq!(stats(&g, first), (2, 3));
    assert_eq!(stats(&g, raider), (3, 4));
    assert_eq!(stats(&g, changeling), (2, 2));
    for id in [first, raider, changeling] {
        assert!(g.keywords(id).contains(Keywords::TRAMPLE));
    }
    for id in [bear, enemy] {
        assert!(!g.keywords(id).contains(Keywords::TRAMPLE));
    }
    let second = put(&mut g, P, "Rageblood Shaman", Battlefield);
    for id in [first, second] {
        assert_eq!(stats(&g, id), (3, 4));
    }
    assert_eq!(stats(&g, raider), (4, 5));
    assert_eq!(stats(&g, enemy), (2, 3));
    g.change_controller(g.object_ref(second), Q);
    assert_eq!(stats(&g, enemy), (3, 4));
    assert_eq!(stats(&g, raider), (3, 4));
    assert_eq!(stats(&g, first), (2, 3));
    g.move_object(first, Graveyard);
    assert!(!g.keywords(raider).contains(Keywords::TRAMPLE));
    assert!(g.keywords(enemy).contains(Keywords::TRAMPLE));
}

#[test]
fn hammer_can_sacrifice_the_mountain_that_paid_for_its_hasty_golem() {
    let mut g = scenario(P);
    let hammer = put(&mut g, P, "Hammer of Purphoros", Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
    let foreign = put(&mut g, Q, "Mountain", Battlefield);
    assert!(g.keywords(ally).contains(Keywords::HASTE));
    assert!(!g.keywords(enemy).contains(Keywords::HASTE));
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: hammer,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let land = put(&mut g, P, "Mountain", Battlefield);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut g, Action::TapMana { card: land });
    announce_activation(&mut g, hammer, 0);
    for invalid in [ally, foreign] {
        let object = g.object_ref(invalid);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(land);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        branch(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 0, 1, 0, 2],
            },
        );
    }
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.object_view(land).zone, Graveyard);
    assert!(g.object_view(hammer).tapped);
    settle(&mut g);
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 1);
    let token = tokens[0];
    let v = g.object_view(token);
    assert_eq!(v.kinds, ARTIFACT_KIND | CREATURE_KIND | ENCHANTMENT_KIND);
    assert_eq!(v.colors, 0);
    assert!(v.has_subtype("Golem"));
    assert_eq!(stats(&g, token), (3, 3));
    assert!(g.keywords(token).contains(Keywords::HASTE));
    let mut removed = g.clone();
    removed.move_object(hammer, Exile);
    assert!(!removed.keywords(token).contains(Keywords::HASTE));
    for child in [&mut g, &mut removed] {
        advance(child, |s| s.state.pending == Pending::Attackers);
        assert_eq!(
            child
                .legal_actions()
                .contains(&Action::Attack { card: token }),
            child.on_battlefield(hammer)
        );
    }
}

fn ping(g: &Game, source: CardId, grantor: CardId) -> Action {
    Action::AnnounceSubtypeGrant {
        source: g.object_ref(source),
        grantor: g.object_ref(grantor),
        ability: 0,
    }
}

#[test]
fn titan_grants_only_ready_friendly_humans_their_own_damage_ability() {
    let mut g = scenario(P);
    let titan = put(&mut g, P, "Titan of Eternal Fire", Battlefield);
    assert_eq!(stats(&g, titan), (5, 6));
    let agent = put(&mut g, P, "Agent of the Fates", Battlefield);
    let enemy = put(&mut g, Q, "Agent of the Fates", Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let victim = put(&mut g, Q, "Colossal Dreadmaw", Battlefield);
    put(&mut g, P, "Whip of Erebos", Battlefield);
    for id in [titan, enemy, bear] {
        let illegal = ping(&g, id, titan);
        reject(&mut g, illegal);
    }
    let action = ping(&g, agent, titan);
    let mut sick = g.clone();
    sick.state.objects[agent as usize].summoning_sick = true;
    reject(&mut sick, action.clone());
    put(&mut sick, P, "Hammer of Purphoros", Battlefield);
    assert!(sick.legal_actions().contains(&action));
    let mut dry = g.clone();
    dry.state.players[P.index()].mana[3] = 0;
    reject(&mut dry, action.clone());

    branch(&mut g, action.clone());
    let mut direct = g.clone();
    aim(&mut direct, Target::Player(Q));
    pay(&mut direct);
    settle(&mut direct);
    assert_eq!(direct.state.players[Q.index()].life, 19);
    aim(&mut g, Target::Card(victim));
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    assert!(g.object_view(agent).tapped);
    assert!(!g.object_view(titan).tapped);
    assert_eq!(g.state.stack[0].source.unwrap().object, g.object_ref(agent));
    reject(&mut g, action);
    g.move_object(titan, Exile);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Graveyard);
    assert_eq!(g.state.players[P.index()].life, 21);
}

#[test]
fn spellheart_uses_its_current_controllers_graveyard_even_outside_play() {
    let mut g = scenario(P);
    let chimera = put(&mut g, P, "Spellheart Chimera", Hand);
    assert_eq!(stats(&g, chimera), (0, 3));
    let instant = put(&mut g, P, "Shock", Graveyard);
    put(&mut g, P, "Divination", Graveyard);
    put(&mut g, P, "Hill Giant", Graveyard);
    put(&mut g, Q, "Forest", Graveyard);
    assert_eq!(stats(&g, chimera), (2, 3));
    cast(&mut g, chimera, None);
    assert_eq!(stats(&g, chimera), (2, 3));
    settle(&mut g);
    assert!(
        g.keywords(chimera)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    g.move_object(instant, Exile);
    assert_eq!(stats(&g, chimera), (1, 3));
    g.change_controller(g.object_ref(chimera), Q);
    assert_eq!(stats(&g, chimera), (0, 3));
    for _ in 0..3 {
        put(&mut g, Q, "Murder", Graveyard);
    }
    assert_eq!(stats(&g, chimera), (3, 3));
    g.move_object(chimera, Graveyard);
    assert_eq!(stats(&g, chimera), (1, 3));
}

#[test]
fn team_grants_share_a_single_query_across_minotaurs_and_unrelated_creatures() {
    for (sources, width) in [
        (1, 40),
        (1, 171),
        (40, 40),
        (40, 171),
        (171, 40),
        (171, 171),
    ] {
        let mut g = scenario(P);
        put(&mut g, P, "Whip of Erebos", Battlefield);
        for _ in 0..sources {
            put(&mut g, P, "Rageblood Shaman", Battlefield);
            put(&mut g, P, "Kragma Warcaller", Battlefield);
        }
        let army: Vec<_> = (0..width)
            .map(|_| put(&mut g, P, "Deathbellow Raider", Battlefield))
            .collect();
        let bear = put(&mut g, P, "Bear Cub", Battlefield);
        let enemy = put(&mut g, Q, "Deathbellow Raider", Battlefield);
        let kindred = put(&mut g, P, "Boggart Mischief", Battlefield);
        let mut recipe = CopyRecipe::new(g.object_view(kindred).card);
        recipe.replacement_subtype = Some(CreatureType::printed("Minotaur"));
        g.set_copy_recipe(g.object_ref(kindred), recipe);
        assert!(g.has_subtype(kindred, "Minotaur") && !g.is_creature(kindred));
        let team = Keywords::TRAMPLE
            .union(Keywords::HASTE)
            .union(Keywords::LIFELINK);
        let count = g.state.objects.len();
        for attacking in [false, true] {
            if attacking {
                g.state.step = Step::Blockers;
                for &card in &army {
                    g.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(Q)),
                        blocked: false,
                    });
                }
            }
            Game::limit_next_legality_check(240 * count);
            let layers = g
                .check_work(|| ability_evaluation::evaluate_abilities(&g))
                .expect("shared abilities should visit each provider once");
            for &id in &army {
                assert!(layers.result.objects[id as usize].keywords.contains(team));
            }
            assert!(
                !layers.result.objects[kindred as usize]
                    .keywords
                    .intersects(team)
            );
            Game::take_layered_stat_work();
            Game::limit_next_legality_check(240 * count);
            g.check_work(|| {
                let query = g.characteristic_query();
                for &id in &army {
                    assert!(query.keywords(id).contains(team));
                    assert_eq!(
                        query.stats(id),
                        Stats {
                            power: 2 + sources as i128,
                            toughness: 3 + sources as i128
                        }
                    );
                }
                assert!(query.keywords(bear).contains(Keywords::LIFELINK));
                assert!(
                    !query
                        .keywords(bear)
                        .intersects(Keywords::TRAMPLE.union(Keywords::HASTE))
                );
                assert!(!query.keywords(enemy).intersects(team));
                assert!(!query.keywords(kindred).intersects(team));
                assert_eq!(query.stats(enemy).power, 2);
            })
            .expect("characteristics should share the subtype index");
            let (visits, _) = Game::take_layered_stat_work();
            assert!(
                visits <= 3 * count,
                "{visits} provider visits for {count} objects"
            );
        }
        g.state.attackers.clear();
        g.change_controller(g.object_ref(army[0]), Q);
        assert_eq!(stats(&g, army[0]), (2, 3));
        assert!(!g.keywords(army[0]).intersects(team));
        put(&mut g, P, "Hammer of Purphoros", Battlefield);
        assert!(g.keywords(bear).contains(Keywords::HASTE));
    }
}
