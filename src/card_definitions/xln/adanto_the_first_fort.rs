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
const VAMPIRE: Card = Card::from_catalogue_id(5575);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: 1,
                amount: 1,
            })],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 2,
                tap: true,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::CreateTokens {
                token: VAMPIRE,
                amount: 1,
                tapped: false,
            }],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
