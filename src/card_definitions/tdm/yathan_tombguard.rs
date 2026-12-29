pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Creatures {
                filter: CreatureFilter::YOURS,
                qualification: DamageQualification::Counter,
            },
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        &[Instruction::draw(1), Instruction::lose_life(1)],
    )],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
