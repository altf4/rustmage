const ABILITY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantPayLifeForSpellsOrNonmanaAbilities],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            exile_self: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        program: &[
            Instruction::ActivationX,
            Instruction::DestroyNonlandsAtMostManaValue(AmountValue::ChosenX),
        ],
        sorcery: true,
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
