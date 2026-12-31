pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellOfKindsTargetsPlayer {
            kinds: INSTANT_OR_SORCERY,
            relation: CastRelation::You,
        }),
        &[
            Instruction::CounterSpellAndCaptureForCopy,
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    INSTANT_OR_SORCERY,
                ))),
                minimum: 2,
                skip: 1,
            },
            Instruction::MayCopyCastSpellWithKeywords(Keywords::NONE),
        ],
    ),
    ..CardRules::EMPTY
};
