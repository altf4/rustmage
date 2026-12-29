// Pinned XMage: live controlled Treasure count and one trigger each turn for
// any other creature's actual death.
const TREASURE_BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::Count(CountFilter {
        subtype: Some("Treasure"),
        ..CountFilter::controlled(ARTIFACT_KIND)
    }),
    1,
    1,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(TREASURE_BONUS)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::BattlefieldDeparture(
            DepartureRule::OTHER_CREATURE_DIES,
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5302), 1)],
    }],
    ..CardRules::EMPTY
};
