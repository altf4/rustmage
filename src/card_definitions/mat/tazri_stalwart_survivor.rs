const MANA: ManaProduction = ManaProduction::Tagged {
    production: &ManaProduction::SourceColorsWithOtherActivation,
    quality: &ManaQuality {
        restriction: ManaRestriction::BattlefieldCreatureActivation,
        spell_bonus: ManaSpellBonus::None,
        retention: ManaRetention::Step,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPermanentTapMana {
            kinds: 1,
            production: MANA,
        }],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [1, 1, 1, 1, 1, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(5)),
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::CreatureWithNonmanaActivation,
                count: MilledCount::All,
                destination: MilledDestination::Hand,
            }),
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
