//! Artifact grants and X announcements use the actual caster, spell and contributors.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

fn contribute(game: &mut Game, donor: CardId, contribution: ConvokeContribution) {
    let object = game.object_ref(donor);
    act(
        game,
        Action::ChooseConvoker {
            object,
            contribution,
        },
    );
}

#[test]
fn colored_x_counts_each_mana_creature_only_once_and_locks_the_chosen_value() {
    const COLORED: CardRules = CardRules {
        effect: Effect::Creature(5, 4),
        extras: &CardExtras {
            has_convoke: true,
            x_symbols: 1,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Steel Leaf Champion").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &COLORED)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, definition, Zone::Hand);
    let elf = put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
    let bears = [(); 2].map(|_| put(&mut game, p, "Bear Cub", Zone::Battlefield));
    let giants = [(); 2].map(|_| put(&mut game, p, "Hill Giant", Zone::Battlefield));
    game.state.players[p.index()].mana = [0; 6];
    act(&mut game, Action::AnnounceCast { card: spell });
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 0,
            maximum: 2
        }]
    );
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    act(&mut game, Action::TapMana { card: elf });
    act(&mut game, Action::BeginConvoke);
    for donor in [elf, giants[0]] {
        let object = game.object_ref(donor);
        reject(
            &mut game,
            Action::ChooseConvoker {
                object,
                contribution: ConvokeContribution::Green,
            },
        );
    }
    for id in bears {
        contribute(&mut game, id, ConvokeContribution::Green);
    }
    for id in giants {
        contribute(&mut game, id, ConvokeContribution::Generic);
    }
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().x, Some(2));
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 5);
    assert!(
        bears
            .into_iter()
            .chain(giants)
            .all(|id| game.object_view(id).tapped)
    );
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
}
