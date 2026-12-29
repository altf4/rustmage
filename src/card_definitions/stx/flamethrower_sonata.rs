pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardOneReflexiveManaValueMatching {
                kinds: 4 | 8,
                ability: 0,
            },
            Instruction::draw(1),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::opposing_permanent(1 | PLANESWALKER_KIND)),
        program: &[Instruction::Damage(AmountValue::DiscardedCardManaValue)],
    }],
    ..CardRules::EMPTY
};
