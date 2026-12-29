const BEHIND_ON_LANDS: StepGuard = StepGuard::at_least(StatValue::OpponentControlsMoreLands, 1);
const FIND_PLAINS: Instruction = Instruction::SearchWithoutShuffle(SearchSpec::to_battlefield(
    SearchFilter::Subtype("Plains"),
    1,
    true,
));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: BEHIND_ON_LANDS,
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(1),
            FIND_PLAINS,
            Instruction::If {
                guard: BEHIND_ON_LANDS,
                skip: 2,
            },
            Instruction::may(1),
            FIND_PLAINS,
            Instruction::ShuffleAfterSearches,
        ],
    }],
    ..CardRules::EMPTY
};
