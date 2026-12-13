//! A controller searches on an exact delayed death, using the last permanent's mana value.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const DEATH_SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::DelayTargetEvent {
            event: DelayedTargetEvent::DiesOnce,
            ability: 0,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::SearchCreatureBelowDepartureManaValueTapped],
    }],
    ..CardRules::EMPTY
};

fn reach_search(g: &mut Game) {
    for _ in 0..15 {
        if matches!(g.state.pending, Pending::EffectSearch { .. }) {
            return;
        }
        choose(g, |a| matches!(a, Action::Pass | Action::PutTrigger { .. }));
    }
    panic!("death did not lead to the search");
}
#[test]
fn delayed_search_uses_the_dead_copys_last_mana_value_and_zero_still_shuffles() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &DEATH_SEARCH)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let target = put(&mut root, p.other(), "Llanowar Elves", Zone::Battlefield);
    root.add_counter(target, CounterKind::PlusOne, 2);
    let large = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let zero = put(&mut root, p.other(), "Marketback Walker", Zone::Battlefield);
    root.add_counter(zero, CounterKind::PlusOne, 1);
    let eligible = put(&mut root, p, "Grizzly Bears", Zone::Library);
    let equal = put(&mut root, p, "Hill Giant", Zone::Library);
    let zero_card = put(&mut root, p, "Marketback Walker", Zone::Library);
    let mark = put(&mut root, p, "Opt", Zone::Hand);
    cast(&mut root, mark, Some(Target::Card(target)));
    settle(&mut root);
    for (blueprint, value) in [(large, 4), (zero, 0)] {
        let mut g = root.clone();
        let transform = put(&mut g, p, "True Polymorph", Zone::Hand);
        announce(
            &mut g,
            transform,
            &[Target::Card(target), Target::Card(blueprint)],
        );
        settle(&mut g);
        assert_eq!(g.object_mana_value(target), value);
        let kill = put(&mut g, p, "Murder", Zone::Hand);
        cast(&mut g, kill, Some(Target::Card(target)));
        reach_search(&mut g);
        assert_eq!(g.actor(), Some(p));
        assert_eq!(g.object_view(target).zone, Zone::Graveyard);
        assert_eq!(g.object_mana_value(target), 1);
        assert!(g.observe(p.other()).actions.is_empty());
        reject(&mut g, Action::ChooseSearch { card: equal });
        let old = g.state.players[p.index()].library.clone();
        let mut decline = g.clone();
        act(&mut decline, Action::FinishSearch);
        settle(&mut decline);
        assert_ne!(old, decline.state.players[p.index()].library);
        if value == 0 {
            reject(&mut g, Action::ChooseSearch { card: zero_card });
            reject(&mut g, Action::ChooseSearch { card: eligible });
            assert_eq!(g.legal_actions(), [Action::Concede, Action::FinishSearch]);
        } else {
            assert!(
                g.legal_actions()
                    .contains(&Action::ChooseSearch { card: zero_card })
            );
            act(&mut g, Action::ChooseSearch { card: eligible });
            if g.legal_actions().contains(&Action::FinishSearch) {
                act(&mut g, Action::FinishSearch);
            }
            settle(&mut g);
            assert_eq!(g.object_view(eligible).zone, Zone::Battlefield);
            assert!(g.object_view(eligible).tapped);
        }
    }
}
