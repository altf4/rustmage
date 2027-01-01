use super::*;
#[path = "../support/ktk_activation.rs"]
mod costs;

pub(super) fn exercise(audit: &mut Audit) {
    let mut t = Deal::new(&["Hill Giant", "Mind Stone", "Snakeskin Veil"])
        .rules("Hill Giant", &costs::EXILE_X)
        .rules("Mind Stone", &costs::COUNTERS_X)
        .start(audit);
    t.resolve("Hill Giant");
    t.resolve("Mind Stone");
    t.main_phase(3);
    t.mana();
    let creature = t.id("Hill Giant");
    t.cast("Snakeskin Veil", Some(Target::Card(creature)));
    t.pass();
    let spell = t.id("Snakeskin Veil");
    for source in ["Mind Stone", "Hill Giant"] {
        t.announce_ability(source, 0);
        t.reject(Action::ChooseX { value: 2 });
        t.act(Action::ChooseX { value: 1 });
        t.target_card("Hill Giant");
        if t.game().legal_actions().contains(&Action::FinishTargets) {
            t.act(Action::FinishTargets);
        }
        t.pay();
        t.act(Action::ChooseCastCost { clause: 1 });
        let payment = if source == "Mind Stone" {
            Action::ChooseCreatureCounterCost {
                object: t.game().object_ref(creature),
                counter: CounterKind::PlusOne,
            }
        } else {
            Action::ChooseAdditionalCost {
                object: t.game().object_ref(spell),
            }
        };
        t.act(payment);
        t.pass();
    }
    assert_eq!(t.game().object_view(spell).zone, Zone::Exile);
    assert_eq!(t.game().counter_count(creature, CounterKind::PlusOne), 0);
    assert!(t.game().object_view(creature).tapped);
}
