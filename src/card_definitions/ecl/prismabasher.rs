// Direct typed behavior from the pinned Oracle and XMage sources.
const COLORS: AmountValue = AmountValue::Stat(StatValue::Colors(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
}));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(5, TargetRule::YOUR_CREATURE),
        program: &[
            // Lock the target count at announcement; the boost is evaluated
            // independently when the ability resolves.
            Instruction::UpToTargets(COLORS),
            Instruction::Grow {
                subject: Subject::Targets,
                amount: COLORS,
                power: 1,
                toughness: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
