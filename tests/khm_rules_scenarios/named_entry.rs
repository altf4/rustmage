use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const BEAR_ENTRY: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::OtherFilteredEntersYou(EntryPredicate::CreatureNamed(
        "Grizzly Bears",
    )),
    targets: TargetPlan::NONE,
    program: &[Instruction::Draw(PlayerSet::Controller, 1)],
};
const BEAR_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[BEAR_ENTRY],
    ..CardRules::EMPTY
};
const ALIAS_OBSERVER: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherFilteredEntersYou(EntryPredicate::CreatureNamed(
            "Hargilde, Kindly Runechanter",
        )),
        ..BEAR_ENTRY
    }],
    ..BEAR_OBSERVER
};
const COPY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::CHANGELING,
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn only_another_matching_creature_triggers_including_an_as_entry_copy() {
    let cub = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BEAR_OBSERVER), (cub, &COPY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 0);

    let copy = spawn(&mut game, p, cub, Zone::Hand);
    cast(&mut game, copy, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseEntryCopy { object: None });
    settle(&mut decline);
    assert_eq!(decline.object_view(copy).name(), "Bear Cub");
    assert!(decline.object_view(copy).has_subtype("Giant"));
    assert_eq!(decline.state.players[p.index()].cards_drawn_this_turn, 0);

    let object = Some(game.object_ref(source));
    act(&mut game, Action::ChooseEntryCopy { object });
    settle(&mut game);
    assert_eq!(game.object_view(copy).name(), "Grizzly Bears");
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
}

#[test]
fn only_a_friendly_creature_with_an_interchangeable_rules_name_triggers() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ALIAS_OBSERVER)]);
    let p = Player::P1;
    let mut root = scenario(p);
    spawn(&mut root, p, Card::GrizzlyBears, Zone::Battlefield);
    let boots = Card::from_name("Swiftfoot Boots").unwrap();
    for (owner, definition, name, count) in [
        (p, Card::HillGiant, "Dustin, Gadget Genius", 1),
        (p.other(), Card::HillGiant, "Dustin, Gadget Genius", 0),
        (p, boots, "Dustin, Gadget Genius", 0),
        (p, Card::HillGiant, "Lucas, the Sharpshooter", 0),
    ] {
        let mut game = root.clone();
        let id = game.state.objects.len() as CardId;
        let recipe = CopyRecipe {
            overrides: Some(CopyOverrides {
                name: Some(name),
                ..CopyOverrides::NONE
            }),
            ..CopyRecipe::new(definition)
        };
        game.stage_copy_creation(owner, recipe, 1);
        assert!(!game.advance_entries());
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.object_view(id).name(), name);
        assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, count);
        assert_eq!(
            game.state.players[p.other().index()].cards_drawn_this_turn,
            0
        );
    }
}

#[test]
fn two_simultaneous_matching_entrants_each_trigger_for_the_other() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BEAR_OBSERVER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let first = game.state.objects.len() as CardId;
    game.stage_copy_creation(p, CopyRecipe::new(Card::GrizzlyBears), 2);
    assert!(!game.advance_entries());
    game.prepare_triggers();
    assert_eq!(game.state.ordering_triggers.len(), 2);
    for id in [first, first + 1] {
        let source = game.object_ref(id);
        assert!(game.state.ordering_triggers.iter().any(|item| {
            item.source
                .is_some_and(|identity| identity.object == source)
        }));
    }
    choose(&mut game, |action| {
        matches!(action, Action::PutTrigger { .. })
    });
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
}
