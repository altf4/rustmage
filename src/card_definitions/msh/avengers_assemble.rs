// Whole Oracle: flash, live Hero creature lord and globally retained public events.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::YOURS.with_subtype("Hero")],
            stats: Stats {
                power: 2,
                toughness: 2,
            },
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::HeroEnteredOrAttackedThisTurn,
            event: &TriggerCondition::EACH_END_STEP,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
