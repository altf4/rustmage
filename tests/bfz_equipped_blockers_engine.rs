use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
    }],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(2, &[]))],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EquippedCreatureBecomesBlockedByColorless,
        &[Instruction::GrantKeywords {
            subject: Subject::Event,
            keywords: Keywords::DEATHTOUCH,
        }],
    )],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn block(game: &mut Game, blocker: CardId, attacker: CardId) {
    act(game, Action::Block { blocker, attacker });
}

#[test]
fn equipment_triggers_for_one_or_more_colorless_blockers_and_retains_its_bearer() {
    let equipment = Card::from_name("Tormentor's Helm").unwrap();
    let _rules = fixture_rules::activate(&[(equipment, &EQUIPMENT)]);
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let plains = put(&mut game, player, "Plains", Zone::Battlefield);
    let island = put(&mut game, player, "Island", Zone::Battlefield);
    let blade = spawn(&mut game, player, equipment, Zone::Hand);
    let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let warrior = put(&mut game, player, "Kargan Intimidator", Zone::Battlefield);
    let colorless = put(&mut game, enemy, "Ornithopter", Zone::Battlefield);
    let other_colorless = put(&mut game, enemy, "Circuit Mender", Zone::Battlefield);
    let colored = put(&mut game, enemy, "Hill Giant", Zone::Battlefield);
    let reattach = put(&mut game, player, "Resolute Strike", Zone::Hand);
    let change_color = put(&mut game, player, "Cerulean Wisps", Zone::Hand);
    cast(&mut game, blade, None);
    settle(&mut game);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: blade,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bearer),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (3, 3));

    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Attackers);
    for card in [bearer, warrior] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    let declared_attackers = game.snapshot();
    pass_pair(&mut game);
    block(&mut game, colored, bearer);
    block(&mut game, colorless, warrior);
    act(&mut game, Action::FinishBlockers);
    assert!(game.state.stack.is_empty());
    assert!(!game.keywords(bearer).contains(Keywords::DEATHTOUCH));
    game.restore(&declared_attackers).unwrap();

    // A printed colorless creature that became blue is not a qualifying blocker.
    act(&mut game, Action::TapMana { card: island });
    cast(&mut game, change_color, Some(Target::Card(colorless)));
    settle(&mut game);
    pass_pair(&mut game);
    block(&mut game, colorless, bearer);
    act(&mut game, Action::FinishBlockers);
    assert!(game.state.stack.is_empty());
    game.restore(&declared_attackers).unwrap();

    pass_pair(&mut game);
    block(&mut game, colorless, bearer);
    block(&mut game, other_colorless, bearer);
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.stack.len(), 1);
    assert!(!game.keywords(bearer).contains(Keywords::DEATHTOUCH));
    act(&mut game, Action::TapMana { card: plains });
    cast(&mut game, reattach, Some(Target::Card(warrior)));
    pass_pair(&mut game);
    let equipment = Some(game.object_ref(blade));
    act(&mut game, Action::ChooseEquipmentAttachment { equipment });
    assert_eq!(
        game.object_view(blade).attached_to,
        Some(game.object_ref(warrior))
    );
    settle(&mut game);
    assert!(game.keywords(bearer).contains(Keywords::DEATHTOUCH));
    assert!(!game.keywords(warrior).contains(Keywords::DEATHTOUCH));
}
