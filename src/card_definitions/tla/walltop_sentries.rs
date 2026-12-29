// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITIES: Keywords = Keywords::REACH.union(Keywords::DEATHTOUCH);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: ABILITIES,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfDies,
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Lesson"),
                    ..CountFilter::in_your_graveyard(0)
                }),
                1,
            ),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(2)],
    }],
    ..CardRules::EMPTY
};
