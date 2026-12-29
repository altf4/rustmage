pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Enters {
            relation: CastRelation::Opponent,
            other: false,
            predicate: EntryPredicate::kinds(CREATURE_KIND),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentEntryTapped(1)],
    }],
    ..CardRules::EMPTY
};
