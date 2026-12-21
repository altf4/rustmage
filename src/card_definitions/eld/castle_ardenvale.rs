const HUMAN: Card = Card::from_catalogue_id(5254);
const WHITE: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        1, 0, 0, 0, 0, 0,
    ]))],
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    exhaust: false,
    cycling: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsSubtype("Plains"),
    activated: &[
        WHITE,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [2, 0, 0, 0, 0, 0],
                mana_component: true,
                ..WHITE.cost
            },
            program: &[Instruction::CreateTokens {
                token: HUMAN,
                amount: 1,
                tapped: false,
            }],
            ..WHITE
        },
    ],
    ..CardRules::EMPTY
};
