use super::*;

const ANGEL: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ReplaceGameLossWithExileAndStartingLife],
    }],
    ..opener(5, 5)
};
const SWEEP: CardRules = spell(&[Instruction::DamagePlayersAndPermanents {
    players: PlayerSet::Opponent,
    permanent_controllers: PlayerSet::Opponent,
    kinds: 1,
    amount: AmountValue::Fixed(20),
}]);

pub(super) fn exercise(audit: &mut Audit) {
    let mut trial = Deal::new(&["Opt"])
        .other(&["Bear Cub", "Grizzly Bears"])
        .rules("Bear Cub", &ANGEL)
        .rules("Grizzly Bears", &ANGEL)
        .rules("Opt", &SWEEP)
        .start(audit);
    trial.resolve("Opt");
    assert_eq!(trial.kind(), K::GameLossReplacement);
    let card = trial.id("Bear Cub");
    let source = trial.game().object_ref(card);
    let choice = trial.game().observe(P1).game_loss_replacement.unwrap();
    assert_eq!(choice.sources.len(), 2);
    assert!(!choice.choosing_destination);
    assert!(trial.game().observe(P0).game_loss_replacement.is_none());
    trial.act(Action::ChooseGameLossReplacement { source });
    assert_eq!(trial.kind(), K::GameLossReplacement);
    let choice = trial.game().observe(P1).game_loss_replacement.unwrap();
    assert_eq!(choice.sources, [source]);
    assert!(choice.choosing_destination);
    trial.act(Action::ChooseGameLossDestination { exile: true });
    assert_eq!(trial.game().object_view(card).zone, Zone::Exile);
    assert_eq!(trial.game().observe(P1).players[P1.index()].life, 20);
    assert_eq!(trial.kind(), K::Priority);
}
