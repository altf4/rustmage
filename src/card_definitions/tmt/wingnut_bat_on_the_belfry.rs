// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
            &[Instruction::ChooseGrantKeywords {
                subject: Subject::Source,
                choices: &[Keywords::FLYING, Keywords::MENACE, Keywords::HASTE],
            }],
        ),
        TriggeredAbility::attacks(&[Instruction::grow_group(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                relation: CastRelation::Any,
                attacking: true,
                ..CreatureFilter::OTHER_YOURS
            }]),
            1,
            0,
        )]),
    ],
    ..CardRules::EMPTY
};
