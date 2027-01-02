pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
            one(TargetRule::OPPOSING_CREATURE),
            &[Instruction::RequireSubjectCombat {
                subject: Subject::Targets,
                requirement: CombatRequirement::Attack,
                duration: CombatRequirementDuration::ThisTurn,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
            &[Instruction::grow_group(
                BattlefieldGroup::Creatures(&[CreatureFilter {
                    attacking: true,
                    ..CreatureFilter::ANY
                }]),
                -1,
                -1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
