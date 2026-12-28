// Authored from pinned Oracle and official release notes; pinned XMage class unavailable.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(-2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SourceNegativePowerCombatDamage],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::GraveyardCardsAtLeast {
            kind: 0,
            minimum: 7,
        },
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [0; 6],
            generic: 0,
            alternatives: &[],
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                kinds: 1 | 64,
                ..SacrificeFilter::OTHER_CREATURE
            })),
            mana_component: false,
            tap: false,
            sacrifice: false,
            exile_self: false,
            discard: false,
            life: 0,
            remove: None,
            loyalty: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            power: -2,
            toughness: 0,
        }],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
