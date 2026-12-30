pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Put a +1/+1 counter on a creature or Vehicle and untap it",
            targets: one(TargetRule::CreatureOrVehicle(CastRelation::Any)),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::Untap(Subject::Targets),
            ],
        },
        SpellMode {
            text: "Return a permanent you control",
            targets: one(TargetRule::your_permanent(0)),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
