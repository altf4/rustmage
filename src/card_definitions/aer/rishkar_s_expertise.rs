// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DrawScaled(
                PlayerSet::Controller,
                AmountValue::GreatestCreaturePower(CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                }),
            ),
            Instruction::CastHandFreeUpToCardManaValue(AmountValue::Fixed(5)),
        ],
    ),
    ..CardRules::EMPTY
};
