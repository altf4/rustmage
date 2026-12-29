pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::YOURS],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OncePerIncarnation(&ActivationGuard::Always),
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::White])),
            one(TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::OPPONENTS
            })),
            &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
        )
    }],
    ..CardRules::EMPTY
};
