// Directly authored from the pinned Oracle and XMage implementation.
use rustmage_core::engine::replacements::TokenGroupView;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    deck_limit: None,
    keywords: Keywords::REACH.union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subtypes: &["Hydra"],
            relation: CastRelation::You,
            subject: DepartureSubject::SelfOrOtherMatching,
            nontoken: true,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokenBatch(&[
            TokenGroupView {
                token: Card::from_catalogue_id(6076),
                amount: 1,
                tapped: false,
            },
            TokenGroupView {
                token: Card::from_catalogue_id(6075),
                amount: 1,
                tapped: false,
            },
        ])],
    }],
    ..CardRules::EMPTY
};
