const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

const TYPE_REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::SourceChosenCardType,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(TYPE_REDUCTION)],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NonlandNoncreatureCardType),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(ManaCost::with_symbols(
            1,
            &[ChoiceColor::White, ChoiceColor::Blue],
        )),
        program: &[Instruction::BlinkSourceUntilEndStep],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
