use rustmage_core::engine::SelfGrantedAbilityKind;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::OTHER_YOURS],
            stats: Stats {
                power: -1,
                toughness: -1,
            },
        }],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black; 2]))
            },
            one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[
                Instruction::CaptureEntryResult,
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::GrantEntryResultPermanentAbility(
                    SelfGrantedAbilityKind::ExileOnLeavingBattlefield,
                ),
            ],
        )
    }],
    ..CardRules::EMPTY
};
