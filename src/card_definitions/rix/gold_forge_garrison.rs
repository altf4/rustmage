// Direct typed rules from the pinned Oracle and XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::any_color(2))],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 4,
                tap: true,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(12305),
                amount: 1,
                tapped: false,
            }],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
