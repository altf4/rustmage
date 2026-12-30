pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::gain_life(2), Instruction::draw(1)],
        ),
        ActivatedAbility::loyalty(
            -1,
            one(TargetRule::CREATURE),
            &[
                Instruction::Tap(Subject::Targets),
                Instruction::PreventNextControllerUntap(Subject::Targets),
            ],
        ),
        ActivatedAbility::loyalty(
            -9,
            one(TargetRule::OPPONENT),
            &[
                Instruction::affect_group(
                    BattlefieldGroup::ControlledBy {
                        players: PlayerSet::Targeted,
                        kinds: 0,
                    },
                    BattlefieldGroupEffect::Tap,
                ),
                Instruction::SkipNextUntapStep(PlayerSet::Targeted),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
