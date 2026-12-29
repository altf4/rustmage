pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtDamageToCreature {
            any_subtype: &["Vampire"],
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyEventPermanent],
    }],
    ..CardRules::EMPTY
};
