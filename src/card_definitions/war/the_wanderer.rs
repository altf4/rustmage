const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

const PREVENTION: ReplacementSpec = ReplacementSpec::PreventNoncombatDamageToYouOrOtherPermanent;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENTION)],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost::loyalty(-2),
        targets: one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerAtLeast(4),
        }),
        program: &[Instruction::EXILE],
        ..LOYALTY
    }],
    ..CardRules::EMPTY
};
