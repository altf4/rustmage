pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::draw(1), Instruction::mill(PlayerSet::Each, 2)],
        ),
        ActivatedAbility::loyalty(
            -5,
            one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
            &[Instruction::return_targets(ReturnSpec::YOUR_CONTROL)],
        ),
        ActivatedAbility::loyalty(
            -11,
            one(TargetRule::OPPONENT),
            &[Instruction::GainControlOfTargetPlayersCreatures],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
