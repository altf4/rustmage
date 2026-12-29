pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersIfCast,
        &[
            Instruction::SacrificeOtherCreaturesRememberGraveyard,
            Instruction::ReturnGraveyardCreaturesToOwnersExceptRemembered,
        ],
    )],
    ..CardRules::EMPTY
};
