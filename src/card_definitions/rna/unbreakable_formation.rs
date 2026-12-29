pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::GrantAndRemember(Keywords::INDESTRUCTIBLE),
            ),
            Instruction::IfCastDuringYourMainPhase { skip: 2 },
            Instruction::PutRememberedPermanentCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
            },
            Instruction::GrantRememberedCreatures(Keywords::VIGILANCE),
        ],
    ),
    ..CardRules::EMPTY
};
