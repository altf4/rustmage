const BONUS: Stats = Stats {
    power: 0,
    toughness: 2,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(BONUS),
            StaticAbilityFragment::AttachmentKeywords(Keywords::HEXPROOF),
            StaticAbilityFragment::AttachmentTrigger(0),
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(
            &TriggerCondition::SelfBlocksOrBecomesBlockedByCreatureWithKeyword(
                Keywords::DEATHTOUCH,
            ),
        ),
        &[Instruction::destroy_permanent(Subject::Event)],
    )],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
