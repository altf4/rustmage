// Only the cards in exile linked to this exact land can supply colors.
const COLORLESS: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        0, 0, 0, 0, 0, 1,
    ]))],
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(3, TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::ExileGraveTargetsLinked],
    }],
    activated: &[
        COLORLESS,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::LinkedExileCardColor)],
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
