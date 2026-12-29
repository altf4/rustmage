const COPY_RIDER: Instruction =
    Instruction::ChooseSaddleRiders(SaddleRiderEffect::CopyNonlegendaryAttacking);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWhileSaddled,
        &[COPY_RIDER, COPY_RIDER],
    )],
    activated: &[ActivatedAbility::saddle::<1>()],
    ..CardRules::EMPTY
};
