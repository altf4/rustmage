pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::TRAMPLE,
    entry: EntryTapped::Always,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Historic,
            ordinal: None,
        },
        &[Instruction::Untap(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
