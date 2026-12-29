// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::OTHER_YOURS.with_subtype("Aetherborn")],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            subtypes: &["Aetherborn"],
            subject: DepartureSubject::SelfOrOtherMatching,
            ..DepartureRule::YOUR_PERMANENT_DIES
        },
        &[Instruction::draw(1), Instruction::lose_life(1)],
    )],
    ..CardRules::EMPTY
};
