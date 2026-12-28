pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Spell,
            TargetRule::ActivatedOrTriggeredAbility { relation: -1 },
        ])),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
