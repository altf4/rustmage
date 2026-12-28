pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtDamageToCreature {
            any_subtype: &["Goblin", "Orc"],
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyEventPermanent],
    }],
    ..CardRules::EMPTY
};
