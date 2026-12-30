// Create the artifacts before measuring the drain, including those newly created tokens.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::create_tokens(Card(5266), 2),
            Instruction::DrainLife {
                amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND))),
                gain: DrainGain::SameAmount,
            },
        ],
    ),
    ..CardRules::EMPTY
};
