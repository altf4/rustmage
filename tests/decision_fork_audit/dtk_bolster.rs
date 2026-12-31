use super::*;

const BOLSTER: CardRules = spell(&[
    Instruction::Bolster(AmountValue::Fixed(3)),
    Instruction::draw(1),
]);

pub(super) fn exercise(audit: &mut Audit) {
    let mut trial = Deal::new(&["Grizzly Bears", "Runeclaw Bear", "Hill Giant", "Opt"])
        .rules("Opt", &BOLSTER)
        .start(audit);
    trial.resolve("Grizzly Bears");
    trial.resolve("Runeclaw Bear");
    trial.resolve("Hill Giant");
    trial.cast("Opt", None);
    trial.pass();
    assert_eq!(trial.kind(), K::EffectChoice);
    let mut refs =
        ["Grizzly Bears", "Runeclaw Bear"].map(|name| trial.game().object_ref(trial.id(name)));
    refs.sort_unstable_by_key(|object| object.card);
    let choice = trial.game().observe(P0).effect_choice.unwrap();
    assert_eq!(choice.candidates, refs);
    assert!(!choice.optional);
    trial.reject(Action::ChooseEffectObject {
        object: trial.game().object_ref(trial.id("Hill Giant")),
    });
    trial.act(Action::ChooseEffectObject {
        object: trial.game().object_ref(trial.id("Runeclaw Bear")),
    });
    assert_eq!(trial.kind(), K::Priority);
    for (name, counters) in [("Grizzly Bears", 0), ("Runeclaw Bear", 3)] {
        assert_eq!(
            trial
                .game()
                .counter_count(trial.id(name), CounterKind::PlusOne),
            counters
        );
    }
}
