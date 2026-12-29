const BONUS: Stats = Stats {
    power: 1,
    toughness: 1,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::AttachmentStats(BONUS),
        StaticAbilityFragment::AttachmentTrigger(0),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
        &[
            Instruction::may_sacrifice_for_grant(SacrificeFilter::SOURCE, 1),
            Instruction::CreateCopyToken {
                subject: Subject::Source,
                amount: 1,
            },
        ],
    )],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: GROUPS,

    ..CardRules::EMPTY
};
