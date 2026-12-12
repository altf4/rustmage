use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn begin(g: &mut Game, card: CardId, ability: u16) {
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}
fn finish(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

#[test]
fn weaver_excludes_itself_and_copies_an_ability_from_another_enchantment_to_a_new_target() {
    let p = Player::P0;
    let mut g = scenario(p);
    let weaver = put(&mut g, p, "Weaver of Harmony", Zone::Battlefield);
    let bearer = put(&mut g, p, "Bearer of Memory", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Fang of Shigeki", Zone::Battlefield);
    assert_eq!(stats(&g, weaver), (2, 2));
    assert_eq!(stats(&g, bearer), (4, 3));
    assert_eq!(stats(&g, enemy), (1, 1));
    begin(&mut g, bearer, 0);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bearer),
        },
    );
    finish(&mut g);
    let original = g.state.stack.last().unwrap().id;
    begin(&mut g, weaver, 0);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Stack(original),
        },
    );
    finish(&mut g);
    assert!(g.object_view(weaver).tapped);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let action = Action::SetStackTarget {
        index: 0,
        target: Target::Card(enemy),
    };
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    act(&mut g, Action::FinishStackTargets);
    settle(&mut g);
    assert_eq!(g.counter_count(bearer, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(enemy, CounterKind::PlusOne), 1);
    assert!(g.keywords(enemy).contains(Keywords::TRAMPLE));
}
