const RECENT_CREATURES: DamageSubject = DamageSubject::Creatures {
    filter: CreatureFilter::YOURS,
    qualification: DamageQualification::EnteredBattlefieldThisTurn,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FIRST_STRIKE
        .union(Keywords::VIGILANCE)
        .union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: RECENT_CREATURES,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
