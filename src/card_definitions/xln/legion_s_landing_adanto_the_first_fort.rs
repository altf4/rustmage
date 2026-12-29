const VAMPIRE: Card = Card::from_catalogue_id(5575);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(VAMPIRE, 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::attack_with(3, AttackerFilter::Any),
            &[Instruction::TransformSource],
        ),
    ],
    ..CardRules::EMPTY
};
