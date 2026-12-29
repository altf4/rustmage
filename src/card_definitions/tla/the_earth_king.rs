// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5708), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::attack_with(1, AttackerFilter::PowerAtLeast(4)),
            &[Instruction::SearchScaled {
                spec: SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true),
                maximum: AmountValue::DeclaredAttackerCount,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
