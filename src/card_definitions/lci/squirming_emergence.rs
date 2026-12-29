const GRAVEYARD_PERMANENTS: AmountValue = AmountValue::Stat(StatValue::Count(
    CountFilter::in_your_graveyard(1 | 2 | 16 | 32 | 64 | 256),
));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueAtMost {
            base: &TargetRule::Object(ObjectTarget {
                kinds: PERMANENT_KINDS,
                nonland: true,
                ..ObjectTarget::YOUR_GRAVEYARD
            }),
            amount: GRAVEYARD_PERMANENTS,
            maximum: None,
        }),
        &[Instruction::return_targets(ReturnSpec::OWNER)],
    ),
    ..CardRules::EMPTY
};
