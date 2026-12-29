// Copy exceptions are copiable; the six counters are a subsequent replaced event.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(0),
            predicate: &TargetPredicate::WithoutSubtype("Aura"),
        }),
        &[Instruction::CreateCounteredCopyToken {
            subject: Subject::Targets,
            exceptions: CopyExceptions::FRACTAL,
            kind: CounterKind::PlusOne,
            amount: 6,
        }],
    ),
    ..CardRules::EMPTY
};
