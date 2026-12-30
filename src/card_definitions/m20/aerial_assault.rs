pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            tapped: true,
            ..ObjectTarget::ANY
        })),
        &[
            Instruction::DESTROY,
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::ControlledCreatureKeywordCount(Keywords::FLYING)),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
