pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Angel", "Cleric"])),
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::EnteringCreatureToughness,
        )],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CreatureFilter::YOURS],
            value: StatValue::ControllerLifeAboveStarting { minimum: 7 },
            stats: Stats {
                power: 2,
                toughness: 2,
            },
        }],
    }],
    ..CardRules::EMPTY
};
