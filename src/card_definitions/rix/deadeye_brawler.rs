// Direct typed behavior from the paired Oracle and pinned XMage sources.
const BLESSED: StepGuard = StepGuard::at_least(StatValue::HasCitysBlessing, 1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::DEATHTOUCH,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Ascend],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: BLESSED,
            event: &TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
