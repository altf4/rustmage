const REDUCTION: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    turn: CostTurn::Any,
    guard: StepGuard::Always,
    amount: SpellReductionAmount::CreaturePower {
        filter: CreatureFilter::YOURS,
        greatest: true,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
    }],
    activated: &[ActivatedAbility::tap(&[
        Instruction::AddMana(ManaProduction::colored(ChoiceColor::Green, 2)),
        Instruction::gain_life(2),
    ])],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::nontoken(CREATURE_KIND)),
        &[
            Instruction::put_counters(Subject::Entering, CounterKind::PlusOne, 1),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
