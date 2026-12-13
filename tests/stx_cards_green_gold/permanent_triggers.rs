use super::*;
use crate::support::{put, reject, scenario, stats};
fn aim(g: &mut Game, id: CardId) {
    checked(
        g,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
}
fn murder(g: &mut Game, p: Player, id: CardId) {
    priority(g, p);
    let card = put(g, p, "Murder", Zone::Hand);
    begin_cast(g, card, None, None, &[Target::Card(id)]);
}

#[test]
fn one_or_more_nontoken_deaths_grant_one_enlarged_inkling_per_turn_and_never_count_enemy_or_token_deaths()
 {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Dramatic Finale", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    murder(&mut g, p, foreign);
    finish(&mut g);
    assert!(factory(&g, p, 8984).is_empty());
    let summoning = put(&mut g, p, "Pest Summoning", Zone::Hand);
    begin_cast(&mut g, summoning, None, None, &[]);
    finish(&mut g);
    let pests = factory(&g, p, 8985);
    assert!(pests.iter().all(|o| (o.power, o.toughness) == (2, 2)));
    murder(&mut g, p, pests[0].id);
    finish(&mut g);
    assert!(factory(&g, p, 8984).is_empty());
    for _ in 0..2 {
        put(&mut g, p, "Hill Giant", Zone::Battlefield);
    }
    let wipe = put(&mut g, p, "Day of Judgment", Zone::Hand);
    begin_cast(&mut g, wipe, None, None, &[]);
    finish(&mut g);
    let first = factory(&g, p, 8984);
    assert_eq!(first.len(), 1);
    assert_eq!((first[0].power, first[0].toughness), (3, 2));
    assert!(first[0].keywords.contains(Keywords::FLYING));
    let late = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    murder(&mut g, p, late);
    finish(&mut g);
    assert_eq!(factory(&g, p, 8984).len(), 1);
    next_main(&mut g);
    let later = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.state.players[p.other().index()].mana = [4; 6];
    murder(&mut g, p.other(), later);
    finish(&mut g);
    assert_eq!(factory(&g, p, 8984).len(), 2);
}

#[test]
fn the_granted_exile_replacement_and_its_payoff_stay_with_the_selected_creature() {
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let source = put(&mut g, p, "Elemental Expressionist", Zone::Battlefield);
    let victim = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    begin_cast(&mut g, shock, None, None, &[Target::Player(q)]);
    reach(&mut g, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    aim(&mut g, victim);
    finish(&mut g);
    murder(&mut g, q, source);
    finish(&mut g);
    assert!(factory(&g, p, 8983).is_empty());
    let mut expired = g.clone();
    next_main(&mut expired);
    expired.state.players[q.index()].mana = [4; 6];
    murder(&mut expired, q, victim);
    finish(&mut expired);
    assert_eq!(expired.object_view(victim).zone, Zone::Graveyard);
    assert!(factory(&expired, p, 8983).is_empty());
    priority(&mut g, q);
    let bounce = put(&mut g, q, "Unsummon", Zone::Hand);
    begin_cast(&mut g, bounce, None, None, &[Target::Card(victim)]);
    finish(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    let made = factory(&g, p, 8983);
    assert_eq!(made.len(), 1);
    assert_eq!((made[0].power, made[0].toughness), (4, 4));
}

#[test]
fn the_attached_spirit_copy_returns_its_exact_stolen_card_to_its_owners_graveyard() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    put(&mut g, p, "Hofri Ghostforge", Zone::Battlefield);
    let victim = put(&mut g, q, "Llanowar Elves", Zone::Battlefield);
    let body = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let change = put(&mut g, p, "True Polymorph", Zone::Hand);
    begin_cast(
        &mut g,
        change,
        None,
        None,
        &[Target::Card(victim), Target::Card(body)],
    );
    finish(&mut g);
    g.change_controller(g.object_ref(victim), p);
    g.add_counter(victim, CounterKind::PlusOne, 2);
    murder(&mut g, p, victim);
    resolve_top(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    let mut stale = g.clone();
    let exile = put(&mut stale, p, "Return to Nature", Zone::Hand);
    begin_cast(&mut stale, exile, Some(2), None, &[Target::Card(victim)]);
    finish(&mut stale);
    assert!(
        !stale
            .observe(p)
            .objects
            .iter()
            .any(|o| o.zone == Zone::Battlefield && o.is_token())
    );
    finish(&mut g);
    let spirit = g
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.zone == Zone::Battlefield && o.is_token())
        .unwrap();
    assert_eq!(
        (spirit.card, spirit.power, spirit.toughness),
        (Card::HillGiant, 4, 4)
    );
    assert!(g.has_subtype(spirit.id, "Spirit"));
    assert!(
        spirit
            .keywords
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    let leave = put(&mut g, p, "Unsummon", Zone::Hand);
    begin_cast(&mut g, leave, None, None, &[Target::Card(spirit.id)]);
    finish(&mut g);
    let returned = g.object_view(victim);
    assert_eq!(
        (returned.card, returned.owner, returned.zone),
        (
            Card::from_name("Llanowar Elves").unwrap(),
            q,
            Zone::Graveyard
        )
    );
}

#[test]
fn only_spirits_already_controlled_as_the_trigger_resolves_receive_the_tap_ability() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Lorehold Apprentice", Zone::Battlefield);
    let spirit = put(&mut g, p, "Stonebound Mentor", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Stonebound Mentor", Zone::Battlefield);
    let bear = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let card = put(&mut g, p, "Shock", Zone::Hand);
    begin_cast(&mut g, card, None, None, &[Target::Player(p.other())]);
    finish(&mut g);
    let late = put(&mut g, p, "Stonebound Mentor", Zone::Battlefield);
    let grant = |g: &Game, id| {
        g.legal_actions()
            .into_iter()
            .find(|a| matches!(a,Action::AnnounceSelfGrantedAbility{source,..} if source.card==id))
    };
    for id in [late, other, bear] {
        assert!(grant(&g, id).is_none());
    }
    let a = grant(&g, spirit).unwrap();
    let mut expired = g.clone();
    next_main(&mut expired);
    assert!(
        expired
            .observe(p)
            .self_granted_abilities
            .unwrap_or_default()
            .is_empty()
    );
    checked(&mut g, a);
    pay(&mut g);
    finish(&mut g);
    assert!(g.object_view(spirit).tapped);
    assert_eq!(g.state.players[p.other().index()].life, 17);
}

#[test]
fn a_dragons_artifact_mana_casts_a_spell_without_sacrificing_the_artifact_and_cannot_fund_a_creature()
 {
    let p = Player::P0;
    let mut g = scenario(p);
    let dragon = put(&mut g, p, "Galazeth Prismari", Zone::Hand);
    begin_cast(&mut g, dragon, None, None, &[]);
    finish(&mut g);
    assert!(g.keywords(dragon).contains(Keywords::FLYING));
    let token = factory(&g, p, 5302);
    assert_eq!(token.len(), 1);
    let source = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    let grantor = g.object_ref(dragon);
    let tap = |card, color: usize| {
        let mut production = [0; 6];
        production[color] = 1;
        Action::TapGrantedMana {
            card,
            grantor,
            production,
        }
    };
    for i in 0..5 {
        assert!(g.legal_actions().contains(&tap(source, i)));
        assert!(g.legal_actions().contains(&tap(token[0].id, i)));
        reject(&mut g, tap(enemy, i));
    }
    reject(&mut g, tap(source, 5));
    g.state.players[p.index()].mana = [0; 6];
    checked(&mut g, tap(source, 3));
    assert!(g.object_view(source).tapped);
    let creature = put(&mut g, p, "Goblin Piker", Zone::Hand);
    let mut deny = g.clone();
    deny.state.players[p.index()].mana[5] = 1;
    deny.state.objects[token[0].id as usize].tapped = true;
    reject(&mut deny, Action::AnnounceCast { card: creature });
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    begin_cast(&mut g, shock, None, None, &[Target::Player(p.other())]);
    finish(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    assert_eq!(g.object_view(source).zone, Zone::Battlefield);
    assert_eq!(factory(&g, p, 5302).len(), 1);
}

#[test]
fn named_opposing_casts_and_large_spell_reductions_apply_at_their_printed_boundaries() {
    let p = Player::P1;
    let mut g = scenario(p);
    let silencer = put(&mut g, p, "Silverquill Silencer", Zone::Hand);
    begin_cast(&mut g, silencer, None, None, &[]);
    resolve_top(&mut g);
    let name = |s| Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(rustmage::CardName::from_name(s).unwrap()),
    };
    reject(&mut g, name("Mountain"));
    checked(&mut g, name("Shock"));
    finish(&mut g);
    let own = put(&mut g, p, "Shock", Zone::Hand);
    begin_cast(&mut g, own, None, None, &[Target::Player(p.other())]);
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    priority(&mut g, p.other());
    let opposite = put(&mut g, p.other(), "Shock", Zone::Hand);
    begin_cast(&mut g, opposite, None, None, &[Target::Player(p)]);
    finish(&mut g);
    assert_eq!(
        (
            g.state.players[p.other().index()].life,
            g.state.players[p.index()].cards_drawn_this_turn
        ),
        (15, 1)
    );
    let mut g = scenario(p);
    let mage = put(&mut g, p, "Spectacle Mage", Zone::Battlefield);
    assert!(g.keywords(mage).contains(Keywords::FLYING));
    let spell = put(&mut g, p, "Silver Scrutiny", Zone::Hand);
    g.state.players[p.index()].mana = [0, 2, 0, 0, 0, 1];
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, Action::ChooseX { value: 2 });
    reject(&mut g, Action::ChooseX { value: 3 });
    let mut g = scenario(p);
    put(&mut g, p, "Spectacle Mage", Zone::Battlefield);
    let s = put(&mut g, p, "Silver Scrutiny", Zone::Hand);
    g.state.players[p.index()].mana = [0, 2, 0, 0, 0, 2];
    begin_cast(&mut g, s, None, Some(3), &[]);
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 3);
}
