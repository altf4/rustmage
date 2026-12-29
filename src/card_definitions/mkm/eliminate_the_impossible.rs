// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(5296), 1),
            Instruction::affect_group(
                &[BattlefieldFilter::OPPOSING_CREATURE],
                BattlefieldGroupEffect::Grow {
                    power: -2,
                    toughness: 0,
                    amount: AmountValue::Fixed(1),
                },
            ),
            Instruction::UnsuspectCreatures {
                filter: CreatureFilter::OPPONENTS,
            },
        ],
    ),
    ..CardRules::EMPTY
};
