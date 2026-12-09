use rustmage_core::engine::SelfGrantedAbilityKind;

const ACTIVATION: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[
                Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(3)),
                Instruction::CaptureEntryResult,
                Instruction::ChooseTargetPlayerGraveyardLandReturn { tapped: true },
                Instruction::GrantEntryResultPermanentAbility(
                    SelfGrantedAbilityKind::ExileOnLeavingBattlefield,
                ),
            ],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 10,
                mana_component: true,
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Search(SearchSpec {
                filter: SearchFilter::Subtype("Praetor"),
                maximum: u64::MAX,
                destination: SearchDestination::Battlefield,
                tapped: false,
                reveal: false,
            })],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
