use rustmage_core::engine::SelfGrantedAbilityKind;

const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            targets: one(TargetRule::OPPONENT),
            program: &[
                Instruction::mill(PlayerSet::Targeted, 3),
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
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(10))
            },
            program: &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Subtype("Praetor"),
                u64::MAX,
                false,
            ))],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
