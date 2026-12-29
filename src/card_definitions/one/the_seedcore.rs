const ONE_POWER: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Filtered {
        base: &TargetRule::CREATURE,
        predicate: &TargetPredicate::PowerAtLeast(1),
    },
    predicate: &TargetPredicate::PowerAtMost(1),
};
const ONE_ONE: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Filtered {
        base: &ONE_POWER,
        predicate: &TargetPredicate::ToughnessAtLeast(1),
    },
    predicate: &TargetPredicate::ToughnessAtMost(1),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::CreatureSpellSubtype("Phyrexian")),
        })]),
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::OpponentPoisonCounters, 3),
            ..ActivatedAbility::battlefield(
                ActivationCost::TAP,
                one(ONE_ONE),
                &[Instruction::grow(Subject::Targets, 2, 1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
