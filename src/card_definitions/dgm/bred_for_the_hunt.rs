pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Creatures {
                filter: CreatureFilter::YOURS,
                qualification: DamageQualification::PlusOne,
            },
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        &[Instruction::may(1), Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
