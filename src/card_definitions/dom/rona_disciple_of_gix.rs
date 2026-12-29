// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::LinkedExilePaidCastAnyOwner(
            CastFilter::Any,
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(0),
            predicate: &TargetPredicate::Historic,
        }),
        program: &[Instruction::may(1), Instruction::EXILE_LINKED],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(4))
        },
        &[Instruction::ExileTopLibrary {
            players: PlayerSet::Controller,
            amount: AmountValue::Fixed(1),
            result: LibraryExile::Link,
        }],
    )],
    ..CardRules::EMPTY
};
