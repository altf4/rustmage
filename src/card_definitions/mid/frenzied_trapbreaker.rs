pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(1)).with_self_sacrifice(),
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[Instruction::DESTROY],
    )],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: one(TargetRule::permanent(
            ARTIFACT_KIND | ENCHANTMENT_KIND,
            TargetRelation::DefendingPlayer,
        )),
        program: &[Instruction::DESTROY],
    }],
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
