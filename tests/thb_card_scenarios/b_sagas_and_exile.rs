//! Saga chapters, delayed Aura returns and exiled-card play windows.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn turn(g: &mut Game) {
    g.begin_step(Step::End);
    passes(g);
}
fn chapter(g: &mut Game, saga: CardId, number: u64) {
    g.begin_step(Step::Main1);
    g.prepare_triggers();
    assert_eq!(g.counter_count(saga, CounterKind::Lore), number);
}

#[test]
fn akroan_war_borrows_until_departure_requires_attacks_and_uses_each_tapped_creatures_own_power() {
    let p = Player::P0;
    let mut g = scenario(p);
    let saga = put(&mut g, p, "The Akroan War", Zone::Hand);
    let victim = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let friendly = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let first = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut g, saga, None);
    passes(&mut g);
    assert_eq!(g.counter_count(saga, CounterKind::Lore), 1);
    aim(&mut g, Target::Card(victim));
    let mut gone = g.clone();
    gone.move_object(saga, Zone::Hand);
    settle(&mut gone);
    assert_eq!(gone.object_view(victim).controller, p.other());
    settle(&mut g);
    assert_eq!(g.object_view(victim).controller, p);
    let mut transferred = g.clone();
    transferred.change_controller(transferred.object_ref(saga), p.other());
    assert_eq!(transferred.object_view(victim).controller, p);
    transferred.move_object(saga, Zone::Exile);
    assert_eq!(transferred.object_view(victim).controller, p.other());
    chapter(&mut g, saga, 2);
    settle(&mut g);
    let mut own = g.clone();
    own.begin_step(Step::BeginCombat);
    passes(&mut own);
    branch(&mut own, Action::FinishAttackers);
    turn(&mut g);
    assert_eq!(g.state.active, p.other());
    let mut combat = g.clone();
    let later = put(&mut combat, p.other(), "Grizzly Bears", Zone::Battlefield);
    combat.begin_step(Step::BeginCombat);
    passes(&mut combat);
    reject(&mut combat, Action::FinishAttackers);
    branch(&mut combat, Action::Attack { card: first });
    reject(&mut combat, Action::FinishAttackers);
    branch(&mut combat, Action::Attack { card: later });
    branch(&mut combat, Action::FinishAttackers);
    turn(&mut g);
    assert_eq!(g.state.active, p);
    assert!(
        g.observe(p)
            .require_opposing_attack_until_next_turn
            .is_none()
    );
    chapter(&mut g, saga, 3);
    assert_eq!(g.object_view(victim).controller, p);
    let land = put(&mut g, p, "Mountain", Zone::Battlefield);
    for id in [friendly, first, land] {
        g.state.objects[id as usize].tapped = true;
    }
    g.state.objects[friendly as usize].gained_keywords = Keywords::LIFELINK;
    let refs = [first, friendly].map(|id| g.object_ref(id));
    settle(&mut g);
    assert_eq!(g.object_view(saga).zone, Zone::Graveyard);
    assert_eq!(g.object_view(victim).controller, p.other());
    assert!(g.on_battlefield(victim) && g.on_battlefield(land));
    assert_eq!(g.state.players[p.index()].life, 23);
    let history = g.observe(p).permanent_damage_history;
    assert_eq!(history.len(), 2);
    for object in refs {
        assert_eq!(g.object_view(object.card).zone, Zone::Graveyard);
        assert!(
            history
                .iter()
                .any(|hit| hit.source == object && hit.recipient == object && hit.amount == 3)
        );
    }
}

#[test]
fn triumph_uses_live_or_last_lore_and_the_final_fight_has_only_one_required_target() {
    let p = Player::P1;
    let mut g = scenario(p);
    let saga = put(&mut g, p, "The Triumph of Anax", Zone::Hand);
    let ally = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast(&mut g, saga, None);
    passes(&mut g);
    for (n, id) in [(1, ally), (2, enemy), (3, ally)] {
        if n > 1 {
            chapter(&mut g, saga, n);
        }
        aim(&mut g, Target::Card(id));
        let before = stats(&g, id);
        if n == 2 {
            let mut fewer = g.clone();
            fewer.remove_all_counters(saga);
            settle(&mut fewer);
            assert_eq!(stats(&fewer, id), before);
            assert!(fewer.keywords(id).contains(Keywords::TRAMPLE));
            let mut gone = g.clone();
            let disenchant = put(&mut gone, p, "Disenchant", Zone::Hand);
            cast(&mut gone, disenchant, Some(Target::Card(saga)));
            settle(&mut gone);
            assert_eq!(gone.object_view(saga).zone, Zone::Graveyard);
            assert_eq!(stats(&gone, id), (before.0 + 2, before.1));
        }
        settle(&mut g);
        assert_eq!(stats(&g, id), (before.0 + i128::from(n), before.1));
        assert!(g.keywords(id).contains(Keywords::TRAMPLE));
        let mut expires = g.clone();
        turn(&mut expires);
        assert_eq!(stats(&expires, id).0, if id == enemy { 2 } else { 3 });
        assert!(!expires.keywords(id).contains(Keywords::TRAMPLE));
    }
    turn(&mut g);
    turn(&mut g);
    chapter(&mut g, saga, 4);
    let pick = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    reject(&mut g, Action::FinishTargets);
    reject(&mut g, pick(enemy));
    branch(&mut g, pick(ally));
    reject(&mut g, pick(other));
    let mut decline = g.clone();
    branch(&mut decline, Action::FinishTargets);
    settle(&mut decline);
    assert_eq!(decline.object_view(ally).damage, 0);
    assert!(decline.on_battlefield(enemy));
    assert_eq!(decline.object_view(saga).zone, Zone::Graveyard);
    aim(&mut g, Target::Card(enemy));
    let mut moved = g.clone();
    moved.move_object(ally, Zone::Hand);
    settle(&mut moved);
    assert_eq!(moved.object_view(enemy).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(ally).damage, 2);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(g.object_view(saga).zone, Zone::Graveyard);
}

fn timestamps(g: &mut Game) {
    while matches!(g.state.pending, Pending::EntryTimestamp { .. }) {
        choose(g, |a| matches!(a, Action::ChooseEntryTimestamp { .. }));
    }
}

#[test]
fn storm_herald_off_turn_returns_auras_together_and_exiles_them_on_departure_or_its_controllers_end()
 {
    let p = Player::P1;
    let mut g = scenario(p.other());
    let god = put(&mut g, p, "Purphoros, Bronze-Blooded", Zone::Battlefield);
    let herald = put(&mut g, p, "Storm Herald", Zone::Hand);
    let host = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Pacifism", Zone::Graveyard);
    let wrong = put(&mut g, p, "Glittering Frost", Zone::Graveyard);
    let spare = put(&mut g, p, "Pacifism", Zone::Graveyard);
    let a = put(&mut g, p, "Mogis's Favor", Zone::Graveyard);
    let b = put(&mut g, p, "Aspect of Manticore", Zone::Graveyard);
    act(&mut g, Action::Pass);
    branch(
        &mut g,
        Action::AnnounceActivate {
            card: god,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut g);
    passes(&mut g);
    let object = g.object_ref(herald);
    branch(&mut g, Action::PutHandPermanent { object });
    g.move_object(god, Zone::Exile);
    assert!(g.keywords(herald).contains(Keywords::HASTE));
    passes(&mut g);
    for id in [foreign, wrong] {
        let object = g.object_ref(id);
        reject(&mut g, Action::SelectGraveyardReturn { object });
    }
    let mut decline = g.clone();
    branch(&mut decline, Action::FinishGraveyardReturn);
    assert_eq!(decline.object_view(a).zone, Zone::Graveyard);
    for id in [a, b] {
        let object = g.object_ref(id);
        branch(&mut g, Action::SelectGraveyardReturn { object });
        reject(&mut g, Action::SelectGraveyardReturn { object });
    }
    branch(&mut g, Action::FinishGraveyardReturn);
    for _ in 0..2 {
        timestamps(&mut g);
        for id in [a, b] {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        for id in [land, other] {
            let object = g.object_ref(id);
            reject(&mut g, Action::ChooseAuraAttachment { object });
        }
        let object = g.object_ref(host);
        branch(&mut g, Action::ChooseAuraAttachment { object });
    }
    timestamps(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, host), (7, 2));
    assert!(g.keywords(host).contains(Keywords::FIRST_STRIKE));
    for id in [a, b] {
        assert_eq!(g.object_view(id).attached_to, Some(g.object_ref(host)));
        assert!(g.object_view(id).exile_on_exit);
    }
    let mut bounce = g.clone();
    let unsummon = put(&mut bounce, p.other(), "Unsummon", Zone::Hand);
    cast(&mut bounce, unsummon, Some(Target::Card(host)));
    settle(&mut bounce);
    assert_eq!(
        [a, b].map(|id| bounce.object_view(id).zone),
        [Zone::Exile; 2]
    );
    g.move_object(a, Zone::Hand);
    assert_eq!(g.object_view(a).zone, Zone::Exile);
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(herald).zone, Zone::Graveyard);
    assert!(g.on_battlefield(b));
    passes(&mut g);
    assert_eq!(g.state.active, p);
    g.begin_step(Step::End);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.object_view(b).zone, Zone::Exile);
    assert_eq!(g.object_view(spare).zone, Zone::Graveyard);
    assert_eq!(stats(&g, host), (3, 3));
}

#[test]
fn giant_triggers_for_attacking_and_for_opposing_spells_but_not_abilities_or_friendly_spells() {
    let p = Player::P1;
    let mut g = scenario(p);
    let giant = put(&mut g, p, "Tectonic Giant", Zone::Battlefield);
    let mut friendly = g.clone();
    let growth = put(&mut friendly, p, "Giant Growth", Zone::Hand);
    cast(&mut friendly, growth, Some(Target::Card(giant)));
    settle(&mut friendly);
    assert_eq!(stats(&friendly, giant), (6, 7));
    let labyrinth = put(&mut g, p.other(), "Labyrinth of Skophos", Zone::Battlefield);
    g.begin_step(Step::BeginCombat);
    passes(&mut g);
    act(&mut g, Action::Attack { card: giant });
    branch(&mut g, Action::FinishAttackers);
    reject(&mut g, Action::ChooseMode { mode: 2 });
    branch(&mut g, Action::ChooseMode { mode: 0 });
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 17);
    assert_eq!(
        g.state.players[p.other().index()].damage_received_this_turn,
        3
    );
    g.state.players[p.other().index()].mana = [0, 0, 0, 0, 0, 4];
    act(&mut g, Action::Pass);
    branch(
        &mut g,
        Action::AnnounceActivate {
            card: labyrinth,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    aim(&mut g, Target::Card(giant));
    pay(&mut g);
    settle(&mut g);
    assert!(g.state.attackers.is_empty());
    assert_eq!(g.state.players[p.other().index()].life, 17);
}

#[test]
fn giant_exiles_two_but_only_one_can_be_played_through_the_end_of_the_next_friendly_turn() {
    let p = Player::P0;
    let mut g = scenario(p);
    let giant = put(&mut g, p, "Tectonic Giant", Zone::Battlefield);
    let untouched = g.top_library_card(p).unwrap();
    let land = put(&mut g, p, "Island", Zone::Library);
    let spell = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let removal = put(&mut g, p.other(), "Murder", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, removal, Some(Target::Card(giant)));
    assert_eq!(g.actor(), Some(p));
    branch(&mut g, Action::ChooseMode { mode: 1 });
    passes(&mut g);
    assert_eq!(g.top_library_card(p), Some(untouched));
    assert_eq!(
        [land, spell].map(|id| g.object_view(id).zone),
        [Zone::Exile; 2]
    );
    reject(&mut g, Action::FinishMilledSelection);
    let object = g.object_ref(untouched);
    reject(&mut g, Action::SelectMilled { object });
    for selected in [land, spell] {
        let mut child = g.clone();
        let object = child.object_ref(selected);
        branch(&mut child, Action::SelectMilled { object });
        if child
            .legal_actions()
            .contains(&Action::FinishMilledSelection)
        {
            branch(&mut child, Action::FinishMilledSelection);
        }
        settle(&mut child);
        assert_eq!(child.object_view(giant).zone, Zone::Graveyard);
        let view = child.observe(p.other());
        assert_eq!(view.exile_permissions.len(), 1);
        assert_eq!(view.exile_permissions[0].object, object);
        let play = Action::PlayLand { card: land };
        let announce = Action::AnnounceExile { card: spell };
        let mut now = child.clone();
        if selected == land {
            reject(&mut now, announce.clone());
            branch(&mut now, play.clone());
            assert!(now.on_battlefield(land));
        } else {
            reject(&mut now, play.clone());
            now.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
            reject(&mut now, announce.clone());
            now.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
            branch(&mut now, announce.clone());
            pay(&mut now);
            settle(&mut now);
            assert!(now.on_battlefield(spell));
        }
        turn(&mut child);
        assert_eq!(child.observe(p).exile_permissions.len(), 1);
        turn(&mut child);
        assert_eq!(child.state.active, p);
        child.begin_step(Step::Main1);
        child.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
        let action = if selected == land { play } else { announce };
        assert!(child.legal_actions().contains(&action));
        turn(&mut child);
        assert!(child.observe(p).exile_permissions.is_empty());
        assert_eq!(child.object_view(selected).zone, Zone::Exile);
    }
}
