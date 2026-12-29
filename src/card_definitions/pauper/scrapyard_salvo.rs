pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::PLAYER,
            TargetRule::PLANESWALKER,
        ])),
        &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::Count(CountFilter::in_your_graveyard(ARTIFACT_KIND)),
        ))],
    ),
    ..CardRules::EMPTY
};
