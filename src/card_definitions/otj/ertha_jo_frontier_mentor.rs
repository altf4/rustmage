const MERCENARY: Card = Card::from_catalogue_id(5612);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(MERCENARY, 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::AbilityActivatedTargetingCreatureOrPlayer,
            &[Instruction::CopyCapturedActivatedAbility],
        ),
    ],
    ..CardRules::EMPTY
};
