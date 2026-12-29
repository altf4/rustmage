pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(INSTANT_OR_SORCERY)),
        &[
            Instruction::counter_unless_pay::<1>(CounterSubject::Targets),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
