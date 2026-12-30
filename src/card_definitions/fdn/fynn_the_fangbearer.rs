pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Creatures {
                filter: CreatureFilter {
                    keyword: Keywords::DEATHTOUCH,
                    ..CreatureFilter::YOURS
                },
                qualification: DamageQualification::Any,
            },
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        &[Instruction::AddPoison(PlayerSet::DamagedPlayer, 2)],
    )],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
