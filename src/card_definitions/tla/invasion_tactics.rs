pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            2,
            2,
        )]),
        TriggeredAbility::untargeted(
            TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Creatures {
                    filter: CreatureFilter::YOURS.with_subtype("Ally"),
                    qualification: DamageQualification::Any,
                },
                combat_only: true,
                opponent_only: false,
                one_or_more: true,
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
