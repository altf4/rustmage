const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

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
            ..ActivationCost::mana(ManaCost::ZERO)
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
